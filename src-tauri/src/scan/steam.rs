use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

use steamlocate::{Library, SteamDir};

use super::{game, Problems};
use crate::model::{InstalledGame, ScanResult, Store};

/// Set in `StateFlags` once a game is playable, even with an update pending.
const FULLY_INSTALLED: u64 = 4;

/// Every Steam installation found, including Flatpak and Snap ones.
pub fn default_roots() -> Vec<PathBuf> {
    // An error here means Steam is not installed.
    steamlocate::locate_all()
        .map(|dirs| dirs.iter().map(|dir| dir.path().to_owned()).collect())
        .unwrap_or_default()
}

pub fn scan(roots: &[PathBuf]) -> ScanResult {
    let mut problems = Problems::default();
    let mut libraries = Vec::new();
    for root in roots {
        libraries.push(root.clone());
        let list = root.join("steamapps").join("libraryfolders.vdf");
        if !list.is_file() {
            continue;
        }
        match SteamDir::from_dir(root).and_then(|steam| steam.library_paths()) {
            Ok(paths) => libraries.extend(paths),
            Err(_) => problems.add(&list),
        }
    }

    let mut visited = HashSet::new();
    let mut games: Vec<InstalledGame> = Vec::new();
    let mut by_id: HashMap<u32, usize> = HashMap::new();
    for path in libraries {
        let steamapps = path.join("steamapps");
        // Symlinked roots lead to the same folder. A missing one is an unplugged drive.
        let Ok(real) = fs::canonicalize(&steamapps) else {
            continue;
        };
        if !visited.insert(real) {
            continue;
        }
        let Ok(library) = Library::from_dir(&path) else {
            problems.add(&steamapps);
            continue;
        };
        let mut ids = library.app_ids().to_vec();
        ids.sort_unstable();
        for id in ids {
            let app = match library.app(id) {
                Some(Ok(app)) => app,
                Some(Err(_)) => {
                    problems.add(&steamapps.join(format!("appmanifest_{id}.acf")));
                    continue;
                }
                None => continue,
            };
            let installed = app
                .state_flags
                .is_some_and(|flags| flags.0 & FULLY_INSTALLED != 0);
            let name = app.name.as_deref().unwrap_or(&app.install_dir);
            if !installed || is_tool(app.app_id, name) {
                continue;
            }
            let workshop = steamapps
                .join("workshop")
                .join(format!("appworkshop_{id}.acf"))
                .is_file();
            if let Some(&index) = by_id.get(&id) {
                games[index].has_workshop_data |= workshop;
                continue;
            }
            let dir = library.resolve_app_dir(&app).to_string_lossy().into_owned();
            let mut found = game(Store::Steam, &id.to_string(), name, Some(dir));
            found.has_workshop_data = workshop;
            by_id.insert(id, games.len());
            games.push(found);
        }
    }
    problems.finish("Steam", games)
}

/// Things Steam installs that are not games.
fn is_tool(id: u32, name: &str) -> bool {
    // Steamworks Common Redistributables, SteamVR and Proton Voice Files.
    if matches!(id, 228980 | 250820 | 3086180) || name.starts_with("Steam Linux Runtime") {
        return true;
    }
    name.strip_prefix("Proton ").is_some_and(|rest| {
        rest.starts_with(|c: char| c.is_ascii_digit())
            || [
                "Experimental",
                "Hotfix",
                "Next",
                "EasyAntiCheat",
                "BattlEye",
            ]
            .iter()
            .any(|kind| rest.starts_with(kind))
    })
}
