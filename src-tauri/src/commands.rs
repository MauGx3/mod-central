use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::model::{GameEntry, InstalledGame, Library, ListStatus, ScanResult, ScanWarning};
use crate::{catalogue, lists, manual, matching};

type Scan = Box<dyn Fn() -> ScanResult + Send + Sync>;
type Fetch = Box<dyn Fn(&str) -> Result<Vec<u8>, String> + Send + Sync>;

#[derive(Default)]
struct State {
    scan: Option<ScanResult>,
    message: Option<String>,
    /// Damaged files found since the last rescan.
    damaged: Vec<ScanWarning>,
}

/// What the commands share. Scanning and fetching are injected for tests.
pub struct Core {
    dir: PathBuf,
    scan: Scan,
    fetch: Fetch,
    /// Guards the cached scan and the added-games file.
    state: Mutex<State>,
    /// One refresh at a time, without blocking the other commands.
    refreshing: Mutex<()>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Core {
    pub fn new(
        dir: PathBuf,
        scan: impl Fn() -> ScanResult + Send + Sync + 'static,
        fetch: impl Fn(&str) -> Result<Vec<u8>, String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            dir,
            scan: Box::new(scan),
            fetch: Box::new(fetch),
            state: Mutex::default(),
            refreshing: Mutex::default(),
        }
    }

    fn manual_path(&self) -> PathBuf {
        self.dir.join("manual.json")
    }

    /// Reads the added games, remembering any damage found on the way.
    fn added(&self, state: &mut State) -> Result<Vec<InstalledGame>, String> {
        let (games, warning) = manual::load(&self.manual_path())?;
        state.damaged.extend(warning);
        Ok(games)
    }

    /// Builds the library from the cached scan, scanning first if there is none.
    fn library(&self, state: &mut State) -> Library {
        let added = self.added(state);
        let scan = state.scan.get_or_insert_with(|| (self.scan)());
        let mut games = scan.games.clone();
        let mut warnings = scan.warnings.clone();
        match added {
            Ok(added) => games.extend(added),
            Err(message) => warnings.push(ScanWarning {
                source: "Added games".to_string(),
                message,
            }),
        }
        warnings.extend(state.damaged.clone());

        let mut seen = HashSet::new();
        games.retain(|game: &InstalledGame| match &game.store_id {
            Some(id) => seen.insert((game.store, id.clone())),
            None => true,
        });
        games.sort_by_cached_key(|game| (game.name.to_lowercase(), game.id.clone()));

        let lists = lists::load(&self.dir);
        let entries = games
            .into_iter()
            .map(|game| GameEntry {
                links: matching::links_for(&game, &lists.catalogue, &lists.nexus),
                game,
            })
            .collect();
        Library {
            entries,
            warnings,
            lists: ListStatus {
                nexus_updated_at: lists.nexus_updated_at,
                catalogue_updated_at: lists.catalogue_updated_at,
                message: state.message.clone(),
            },
        }
    }

    pub fn get_library(&self) -> Result<Library, String> {
        let mut state = lock(&self.state);
        state.scan = None;
        state.damaged.clear();
        Ok(self.library(&mut state))
    }

    pub fn refresh_lists(&self, force: bool) -> Result<Library, String> {
        let _refreshing = lock(&self.refreshing);
        let message = lists::refresh(&self.dir, force, &self.fetch);
        let mut state = lock(&self.state);
        state.message = message;
        Ok(self.library(&mut state))
    }

    pub fn add_game(&self, name: String) -> Result<Library, String> {
        let mut state = lock(&self.state);
        // Read first, so damage is remembered even if the change fails.
        let _ = self.added(&mut state);
        manual::add(&self.manual_path(), &name)?;
        Ok(self.library(&mut state))
    }

    pub fn remove_game(&self, id: &str) -> Result<Library, String> {
        let mut state = lock(&self.state);
        // Read first, so damage is remembered even if the change fails.
        let _ = self.added(&mut state);
        manual::remove(&self.manual_path(), id)?;
        Ok(self.library(&mut state))
    }
}

/// Runs blocking work away from the main thread.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| e.to_string())?
}

async fn with_core(
    app: AppHandle,
    work: impl FnOnce(&Core) -> Result<Library, String> + Send + 'static,
) -> Result<Library, String> {
    blocking(move || work(&app.state::<Core>())).await
}

#[tauri::command]
pub async fn get_library(app: AppHandle) -> Result<Library, String> {
    with_core(app, Core::get_library).await
}

#[tauri::command]
pub async fn refresh_lists(app: AppHandle, force: bool) -> Result<Library, String> {
    with_core(app, move |core| core.refresh_lists(force)).await
}

#[tauri::command]
pub async fn add_game(app: AppHandle, name: String) -> Result<Library, String> {
    with_core(app, move |core| core.add_game(name)).await
}

#[tauri::command]
pub async fn remove_game(app: AppHandle, id: String) -> Result<Library, String> {
    with_core(app, move |core| core.remove_game(&id)).await
}

fn check_link(url: &str) -> Result<String, String> {
    catalogue::safe_url(url)
        .map(String::from)
        .ok_or_else(|| "Only secure (https) web links can be opened.".to_string())
}

#[tauri::command]
pub async fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    let url = check_link(&url)?;
    blocking(move || {
        app.opener()
            .open_url(url, None::<&str>)
            .map_err(|e| format!("Could not open the link: {e}"))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ScanWarning, Store};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    fn found(store: Store, id: &str, name: &str) -> InstalledGame {
        InstalledGame {
            id: format!("{store:?}:{id}").to_lowercase(),
            name: name.into(),
            store,
            store_id: Some(id.into()),
            install_dir: None,
            launcher: None,
            has_workshop_data: false,
        }
    }

    fn core(dir: &std::path::Path, scans: Arc<AtomicUsize>) -> Core {
        Core::new(
            dir.to_path_buf(),
            move || {
                scans.fetch_add(1, Ordering::SeqCst);
                ScanResult {
                    games: vec![
                        found(Store::Steam, "1", "beta"),
                        found(Store::Epic, "1", "Alpha"),
                        found(Store::Epic, "1", "Alpha"),
                        found(Store::Gog, "1", "beta"),
                    ],
                    warnings: vec![ScanWarning {
                        source: "Steam".into(),
                        message: "broken".into(),
                    }],
                }
            },
            |_| Err("offline".into()),
        )
    }

    #[test]
    fn dedupes_by_store_and_id_and_sorts() {
        let dir = tempfile::tempdir().unwrap();
        let library = core(dir.path(), Arc::default()).get_library().unwrap();
        let ids: Vec<_> = library.entries.iter().map(|e| e.game.id.as_str()).collect();
        assert_eq!(ids, ["epic:1", "gog:1", "steam:1"]);
        assert_eq!(library.warnings.len(), 1);
        assert!(!library.entries[0].links.is_empty());
    }

    #[test]
    fn only_get_library_rescans_and_failures_are_reported() {
        let dir = tempfile::tempdir().unwrap();
        let scans = Arc::new(AtomicUsize::new(0));
        let core = core(dir.path(), scans.clone());
        let library = core.refresh_lists(false).unwrap();
        assert!(library
            .lists
            .message
            .unwrap()
            .starts_with("Could not update"));
        assert_eq!(library.entries.len(), 3);
        let library = core.add_game("Zed".into()).unwrap();
        assert_eq!(library.entries.len(), 4);
        assert!(library.lists.message.is_some());
        let id = library.entries[3].game.id.clone();
        assert_eq!(core.remove_game(&id).unwrap().entries.len(), 3);
        assert!(core.remove_game("steam:1").is_err());
        assert_eq!(scans.load(Ordering::SeqCst), 1);
        core.get_library().unwrap();
        assert_eq!(scans.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn concurrent_adds_are_all_kept() {
        let dir = tempfile::tempdir().unwrap();
        let core = core(dir.path(), Arc::default());
        std::thread::scope(|scope| {
            for i in 0..16 {
                let core = &core;
                scope.spawn(move || core.add_game(format!("Game {i}")).unwrap());
                scope.spawn(move || core.refresh_lists(true).unwrap());
            }
        });
        assert_eq!(core.get_library().unwrap().entries.len(), 19);
    }

    #[test]
    fn open_link_refuses_anything_but_https() {
        assert!(check_link("https://www.moddb.com/games/doom").is_ok());
        assert!(check_link("http://www.moddb.com").is_err());
        assert!(check_link("https://me@moddb.com").is_err());
        assert!(check_link("file:///tmp/x").is_err());
    }

    #[test]
    fn damaged_file_warning_lasts_until_the_next_rescan() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("manual.json");
        let core = core(dir.path(), Arc::default());
        let warned = |library: Library| {
            library
                .warnings
                .iter()
                .filter(|w| w.source == "Added games")
                .count()
        };
        std::fs::write(&path, "{oops").unwrap();
        assert_eq!(warned(core.get_library().unwrap()), 1);
        assert_eq!(warned(core.refresh_lists(false).unwrap()), 1);
        assert_eq!(warned(core.add_game("Zed".into()).unwrap()), 1);
        assert_eq!(warned(core.get_library().unwrap()), 0);
        // Also kept when the command that found the damage fails.
        std::fs::write(&path, "{oops").unwrap();
        assert!(core.remove_game("manual:1").is_err());
        assert_eq!(warned(core.refresh_lists(false).unwrap()), 1);
    }
}
