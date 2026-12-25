use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::{folder_name, game, text, Problems};
use crate::model::{InstalledGame, ScanResult, Store};

/// One subkey of GOG's `Games` registry key.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub struct RegistryEntry {
    pub key: String,
    pub values: HashMap<String, String>,
}

/// Games in GOG's registry entries. Entries that depend on another game are DLC,
/// and ones without an install folder are left over from an uninstall.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub fn from_registry(entries: &[RegistryEntry]) -> Vec<InstalledGame> {
    entries
        .iter()
        .filter_map(|entry| {
            let value = |name: &str| {
                let value = entry.values.get(name);
                value.map(String::as_str).filter(|v| !v.is_empty())
            };
            if value("dependsOn").is_some() {
                return None;
            }
            let path = value("path").filter(|path| Path::new(path).is_dir())?;
            let name = value("gameName").or_else(|| folder_name(path))?;
            let id = value("gameID").unwrap_or(&entry.key);
            Some(game(Store::Gog, id, name, Some(path.into())))
        })
        .collect()
}

/// Folders holding `.app` bundles. GOG on Windows uses the registry instead.
pub fn default_roots() -> Vec<PathBuf> {
    if !cfg!(target_os = "macos") {
        return Vec::new();
    }
    let mut roots = vec![PathBuf::from("/Applications")];
    roots.extend(dirs::home_dir().map(|home| home.join("Applications")));
    roots
}

/// The games GOG has installed on this computer.
pub fn scan_installed() -> ScanResult {
    #[cfg(windows)]
    return windows::scan();
    #[cfg(not(windows))]
    scan(&default_roots())
}

/// Finds `goggame-<id>.info` files in macOS app bundles.
#[cfg_attr(windows, allow(dead_code))]
pub fn scan(roots: &[PathBuf]) -> ScanResult {
    let mut problems = Problems::default();
    let mut games = Vec::new();
    for root in roots {
        for app in problems.list(root) {
            if app.extension().is_none_or(|ext| ext != "app") {
                continue;
            }
            for dir in [app.join("Contents").join("Resources"), app.clone()] {
                // Other apps may be unreadable; that is not GOG's problem.
                let Ok(files) = std::fs::read_dir(dir) else {
                    continue;
                };
                for file in files.flatten() {
                    let file_name = file.file_name();
                    let file_name = file_name.to_string_lossy();
                    if !file_name.starts_with("goggame-") || !file_name.ends_with(".info") {
                        continue;
                    }
                    let Some(info) = problems.json(&file.path()) else {
                        continue;
                    };
                    let Some(id) = text(&info, "gameId") else {
                        problems.add(&file.path());
                        continue;
                    };
                    // DLC names the base game as its root.
                    if text(&info, "rootGameId").is_some_and(|root| root != id) {
                        continue;
                    }
                    let path = app.to_string_lossy();
                    if let Some(name) = text(&info, "name").or_else(|| folder_name(&path)) {
                        games.push(game(Store::Gog, id, name, Some(path.to_string())));
                    }
                }
            }
        }
    }
    problems.finish("GOG", games)
}

#[cfg(windows)]
mod windows {
    use std::io::ErrorKind;

    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};
    use winreg::RegKey;

    use super::{from_registry, Problems, RegistryEntry};
    use crate::model::ScanResult;

    const GAMES: &str = r"SOFTWARE\WOW6432Node\GOG.com\Games";

    pub(super) fn scan() -> ScanResult {
        let mut problems = Problems::default();
        let mut entries = Vec::new();
        let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
        match machine.open_subkey_with_flags(GAMES, KEY_READ) {
            Ok(games) => {
                for key in games.enum_keys().flatten() {
                    let Ok(subkey) = games.open_subkey_with_flags(&key, KEY_READ) else {
                        problems.add("the registry".as_ref());
                        continue;
                    };
                    let values = ["gameName", "gameID", "path", "dependsOn"]
                        .into_iter()
                        .filter_map(|name| Some((name.into(), subkey.get_value(name).ok()?)))
                        .collect();
                    entries.push(RegistryEntry { key, values });
                }
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(_) => problems.add("the registry".as_ref()),
        }
        problems.finish("GOG", from_registry(&entries))
    }
}
