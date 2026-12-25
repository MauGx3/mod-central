//! Finds installed games. Each launcher takes its root paths so tests run on any OS.
//! Nothing here writes to, or locks, a launcher's files.

pub mod epic;
pub mod gog;
pub mod heroic;
pub mod lutris;
pub mod steam;

use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::model::{InstalledGame, ScanResult, ScanWarning, Store};

pub fn scan_all() -> ScanResult {
    let results = [
        steam::scan(&steam::default_roots()),
        gog::scan_installed(),
        epic::scan(&epic::default_roots()),
        heroic::scan(&heroic::default_roots()),
        lutris::scan(&lutris::default_roots()),
    ];
    let mut all = ScanResult::default();
    for result in results {
        all.games.extend(result.games);
        all.warnings.extend(result.warnings);
    }
    all
}

/// Files of one launcher that exist but could not be read.
#[derive(Default)]
struct Problems(Vec<String>);

impl Problems {
    fn add(&mut self, path: &Path) {
        let name = path.file_name().unwrap_or(path.as_os_str());
        self.0.push(name.to_string_lossy().into_owned());
    }

    /// The file's text. A missing file is silent.
    fn read(&mut self, path: &Path) -> Option<String> {
        match fs::read_to_string(path) {
            Ok(text) => Some(text),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(_) => {
                self.add(path);
                None
            }
        }
    }

    /// The file as a JSON object. A missing file is silent.
    fn json(&mut self, path: &Path) -> Option<Value> {
        let text = self.read(path)?;
        match serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}')) {
            Ok(value) if value.is_object() => Some(value),
            _ => {
                self.add(path);
                None
            }
        }
    }

    /// The paths in a folder, sorted. A missing folder is silent.
    fn list(&mut self, dir: &Path) -> Vec<PathBuf> {
        match fs::read_dir(dir) {
            Ok(entries) => {
                let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
                paths.sort();
                paths
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            Err(_) => {
                self.add(dir);
                Vec::new()
            }
        }
    }

    /// One launcher's result: each game once, and at most one warning.
    fn finish(self, source: &str, mut games: Vec<InstalledGame>) -> ScanResult {
        let mut seen = HashSet::new();
        games.retain(|game| seen.insert(game.id.clone()));
        let warning = self.0.first().map(|first| {
            let others = match self.0.len() - 1 {
                0 => String::new(),
                1 => " and 1 other file".into(),
                n => format!(" and {n} other files"),
            };
            ScanWarning {
                source: source.into(),
                message: format!("Could not read {first}{others}. Some games may be missing."),
            }
        });
        ScanResult {
            games,
            warnings: warning.into_iter().collect(),
        }
    }
}

fn game(store: Store, store_id: &str, name: &str, install_dir: Option<String>) -> InstalledGame {
    let prefix = match store {
        Store::Steam => "steam",
        Store::Gog => "gog",
        Store::Epic => "epic",
        Store::Lutris => "lutris",
        Store::Manual => "manual",
    };
    InstalledGame {
        id: format!("{prefix}:{store_id}"),
        name: name.into(),
        store,
        store_id: Some(store_id.into()),
        install_dir: install_dir.filter(|dir| !dir.is_empty()),
        launcher: None,
        has_workshop_data: false,
    }
}

/// A non-empty string field of a JSON object.
fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key)?.as_str().filter(|text| !text.is_empty())
}

/// The last folder of a path written by either Windows or Unix, without ".app".
fn folder_name(path: &str) -> Option<&str> {
    let name = path.rsplit(['/', '\\']).find(|part| !part.is_empty())?;
    Some(name.strip_suffix(".app").unwrap_or(name))
}

#[cfg(test)]
mod tests;
