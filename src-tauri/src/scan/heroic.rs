use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{folder_name, game, text, Problems};
use crate::model::{InstalledGame, ScanResult, Store};

/// Heroic's config folder, native and Flatpak.
pub fn default_roots() -> Vec<PathBuf> {
    // %APPDATA%, ~/Library/Application Support or $XDG_CONFIG_HOME.
    let mut roots: Vec<_> = dirs::config_dir()
        .map(|dir| dir.join("heroic"))
        .into_iter()
        .collect();
    if cfg!(target_os = "linux") {
        roots.extend(
            dirs::home_dir()
                .map(|home| home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic")),
        );
    }
    roots
}

pub fn scan(roots: &[PathBuf]) -> ScanResult {
    let mut problems = Problems::default();
    let mut games = Vec::new();
    for root in roots {
        epic(root, &mut problems, &mut games);
        gog(root, &mut problems, &mut games);
    }
    for game in &mut games {
        game.launcher = Some("Heroic".into());
    }
    problems.finish("Heroic", games)
}

/// Legendary's `installed.json`: an object keyed by app name.
fn epic(root: &Path, problems: &mut Problems, games: &mut Vec<InstalledGame>) {
    let path = root.join("legendaryConfig/legendary/installed.json");
    let Some(Value::Object(installed)) = problems.json(&path) else {
        return;
    };
    for (id, entry) in &installed {
        if !entry.is_object() {
            problems.add(&path);
            continue;
        }
        if entry.get("is_dlc").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let dir = text(entry, "install_path");
        let name = text(entry, "title").or_else(|| dir.and_then(folder_name));
        games.push(game(
            Store::Epic,
            id,
            name.unwrap_or(id),
            dir.map(String::from),
        ));
    }
}

/// GOG's `installed.json` has no titles; they come from the library cache.
fn gog(root: &Path, problems: &mut Problems, games: &mut Vec<InstalledGame>) {
    let path = root.join("gog_store/installed.json");
    let Some(file) = problems.json(&path) else {
        return;
    };
    let Some(installed) = file.get("installed").and_then(Value::as_array) else {
        problems.add(&path);
        return;
    };
    let cache = problems.json(&root.join("store_cache/gog_library.json"));
    let titles: HashMap<&str, &str> = cache
        .as_ref()
        .and_then(|cache| cache.get("games")?.as_array())
        .into_iter()
        .flatten()
        .filter_map(|entry| Some((text(entry, "app_name")?, text(entry, "title")?)))
        .collect();
    for entry in installed {
        let Some(id) = text(entry, "appName") else {
            problems.add(&path);
            continue;
        };
        if entry.get("is_dlc").and_then(Value::as_bool) == Some(true) || id == "gog-redist" {
            continue;
        }
        let dir = text(entry, "install_path");
        let name = titles.get(id).copied();
        let name = name.or_else(|| dir.and_then(folder_name)).unwrap_or(id);
        games.push(game(Store::Gog, id, name, dir.map(String::from)));
    }
}
