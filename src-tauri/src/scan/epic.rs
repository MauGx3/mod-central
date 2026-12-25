use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{folder_name, game, text, Problems};
use crate::model::{InstalledGame, ScanResult, Store};

/// Where the Epic Games Launcher keeps one manifest per installed item.
pub fn default_roots() -> Vec<PathBuf> {
    let base = if cfg!(windows) {
        Some(
            std::env::var_os("ProgramData").map_or_else(|| r"C:\ProgramData".into(), PathBuf::from),
        )
    } else if cfg!(target_os = "macos") {
        dirs::data_dir()
    } else {
        None
    };
    base.map(|base| base.join("Epic/EpicGamesLauncher/Data/Manifests"))
        .into_iter()
        .collect()
}

pub fn scan(roots: &[PathBuf]) -> ScanResult {
    let mut problems = Problems::default();
    let mut games = Vec::new();
    for root in roots {
        for path in problems.list(root) {
            if path.extension().is_none_or(|ext| ext != "item") {
                continue;
            }
            let Some(item) = problems.json(&path) else {
                continue;
            };
            let Some(id) = text(&item, "AppName") else {
                problems.add(&path);
                continue;
            };
            games.extend(parse(&item, id));
        }
    }
    problems.finish("Epic", games)
}

/// `None` for incomplete or removed installs, DLC and things that are not games.
fn parse(item: &Value, id: &str) -> Option<InstalledGame> {
    let incomplete = item.get("bIsIncompleteInstall").and_then(Value::as_bool) == Some(true);
    let dlc = text(item, "MainGameAppName").is_some_and(|main| main != id);
    let not_game = item
        .get("AppCategories")
        .and_then(Value::as_array)
        .is_some_and(|list| !list.iter().any(|c| c.as_str() == Some("games")));
    if incomplete || dlc || not_game {
        return None;
    }
    // Epic leaves manifests behind after an uninstall.
    let dir = text(item, "InstallLocation").filter(|dir| Path::new(dir).is_dir())?;
    let name = text(item, "DisplayName").or_else(|| folder_name(dir))?;
    Some(game(Store::Epic, id, name, Some(dir.into())))
}
