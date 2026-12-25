//! Games added by hand.

use std::io::ErrorKind;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::lists::write_atomically;
use crate::model::{InstalledGame, ScanWarning, Store};

const MAX_NAME: usize = 200;

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    games: Vec<SavedGame>,
}

#[derive(Serialize, Deserialize)]
struct SavedGame {
    id: String,
    name: String,
}

fn warning(message: &str) -> ScanWarning {
    ScanWarning {
        source: "Added games".to_string(),
        message: message.to_string(),
    }
}

fn millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

/// Reads the file. A corrupt one is renamed, so it is never overwritten.
fn read(path: &Path) -> Result<(Saved, Option<ScanWarning>), String> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok((Saved::default(), None)),
        Err(e) => return Err(format!("Could not read your added games: {e}")),
    };
    if let Ok(saved) = serde_json::from_slice(&bytes) {
        return Ok((saved, None));
    }
    let mut number = millis();
    let aside = loop {
        let aside = path.with_extension(format!("corrupt-{number}.json"));
        if !aside.exists() {
            break aside;
        }
        number += 1;
    };
    std::fs::rename(path, aside)
        .map_err(|e| format!("Could not set aside the damaged list of added games: {e}"))?;
    let message = "The list of games you added was damaged. A copy was kept next to it.";
    Ok((Saved::default(), Some(warning(message))))
}

fn save(path: &Path, saved: &Saved) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(saved).map_err(|e| e.to_string())?;
    write_atomically(path, &bytes).map_err(|e| format!("Could not save your added games: {e}"))
}

pub fn load(path: &Path) -> Result<(Vec<InstalledGame>, Option<ScanWarning>), String> {
    let (saved, warning) = read(path)?;
    let games = saved
        .games
        .into_iter()
        .map(|game| InstalledGame {
            id: game.id,
            name: game.name,
            store: Store::Manual,
            store_id: None,
            install_dir: None,
            launcher: None,
            has_workshop_data: false,
        })
        .collect();
    Ok((games, warning))
}

pub fn add(path: &Path, name: &str) -> Result<Option<ScanWarning>, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Enter a game name.".into());
    }
    if name.chars().count() > MAX_NAME {
        return Err(format!("Use {MAX_NAME} characters or fewer."));
    }
    if name.chars().any(char::is_control) {
        return Err("The name has characters that cannot be used.".into());
    }
    let (mut saved, warning) = read(path)?;
    let lower = name.to_lowercase();
    if saved.games.iter().any(|g| g.name.to_lowercase() == lower) {
        return Err("You have already added that game.".into());
    }
    let mut number = millis();
    while saved
        .games
        .iter()
        .any(|g| g.id == format!("manual:{number}"))
    {
        number += 1;
    }
    saved.games.push(SavedGame {
        id: format!("manual:{number}"),
        name: name.to_string(),
    });
    save(path, &saved)?;
    Ok(warning)
}

pub fn remove(path: &Path, id: &str) -> Result<Option<ScanWarning>, String> {
    if !id.starts_with("manual:") {
        return Err("Only games you added can be removed.".into());
    }
    let (mut saved, warning) = read(path)?;
    let before = saved.games.len();
    saved.games.retain(|g| g.id != id);
    if saved.games.len() == before {
        return Err("That game is no longer in your list.".into());
    }
    save(path, &saved)?;
    Ok(warning)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_trims_and_removes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub/manual.json");
        add(&path, "  Pokémon  ").unwrap();
        add(&path, "Other").unwrap();
        let (games, warning) = load(&path).unwrap();
        assert_eq!(warning, None);
        assert_eq!(games[0].name, "Pokémon");
        assert_eq!(games[0].store, Store::Manual);
        assert_ne!(games[0].id, games[1].id);
        remove(&path, &games[0].id).unwrap();
        assert_eq!(load(&path).unwrap().0.len(), 1);
        assert!(remove(&path, "manual:nope").is_err());
        assert!(remove(&path, "steam:1").is_err());
    }

    #[test]
    fn rejects_bad_names() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("manual.json");
        assert!(add(&path, "   ").is_err());
        assert!(add(&path, &"é".repeat(201)).is_err());
        assert!(add(&path, "a\nb").is_err());
        add(&path, &"é".repeat(200)).unwrap();
        add(&path, "Doom").unwrap();
        assert!(add(&path, " doom ").is_err());
        add(&path, "Doom II").unwrap();
    }

    #[test]
    fn keeps_a_corrupt_file_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("manual.json");
        for (i, text) in ["{oops", "also bad"].iter().enumerate() {
            std::fs::write(&path, text).unwrap();
            let warning = add(&path, &format!("New {i}")).unwrap();
            assert!(warning.is_some());
            std::fs::remove_file(&path).unwrap();
        }
        let kept: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
            .collect();
        assert_eq!(kept.len(), 2);
        assert!(kept.contains(&"{oops".to_string()));
    }
}
