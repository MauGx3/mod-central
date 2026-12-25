use std::path::{Path, PathBuf};

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use rusqlite::{Connection, OpenFlags, Row};

use super::{game, Problems};
use crate::model::{InstalledGame, ScanResult, Store};

/// Characters left as they are in a database address.
const PATH: &AsciiSet = &NON_ALPHANUMERIC.remove(b'/').remove(b':');

/// Lutris's data folder, native and Flatpak. Lutris only runs on Linux.
pub fn default_roots() -> Vec<PathBuf> {
    if !cfg!(target_os = "linux") {
        return Vec::new();
    }
    let native = dirs::data_dir().map(|dir| dir.join("lutris"));
    let flatpak = dirs::home_dir().map(|home| home.join(".var/app/net.lutris.Lutris/data/lutris"));
    native.into_iter().chain(flatpak).collect()
}

pub fn scan(roots: &[PathBuf]) -> ScanResult {
    let mut problems = Problems::default();
    let mut games = Vec::new();
    for root in roots {
        let path = root.join("pga.db");
        if path.is_file() && read(&path, &mut games).is_err() {
            problems.add(&path);
        }
    }
    problems.finish("Lutris", games)
}

/// Opens the database without writing to it or locking it.
fn open(path: &Path) -> rusqlite::Result<Connection> {
    let path = path.to_string_lossy().replace('\\', "/");
    let slash = if path.starts_with('/') { "" } else { "/" };
    let path = utf8_percent_encode(&path, PATH);
    // `immutable` stops SQLite taking locks or creating journal files.
    Connection::open_with_flags(
        format!("file://{slash}{path}?immutable=1"),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
    )
}

fn read(path: &Path, games: &mut Vec<InstalledGame>) -> rusqlite::Result<()> {
    let database = open(path)?;
    let mut query = database.prepare(
        "SELECT id, name, slug, runner, directory, service FROM games WHERE installed = 1",
    )?;
    let mut rows = query.query([])?;
    let mut bad_row = Ok(());
    while let Some(row) = rows.next()? {
        match parse(row) {
            Ok(found) => games.extend(found),
            Err(error) => bad_row = Err(error),
        }
    }
    bad_row
}

/// `None` for Steam games, which the Steam scan covers, and unnamed rows.
fn parse(row: &Row) -> rusqlite::Result<Option<InstalledGame>> {
    let text = |column: &str| -> rusqlite::Result<Option<String>> {
        let value: Option<String> = row.get(column)?;
        Ok(value.filter(|v| !v.is_empty()))
    };
    if text("service")?.as_deref() == Some("steam") || text("runner")?.as_deref() == Some("steam") {
        return Ok(None);
    }
    let slug = text("slug")?;
    let Some(name) = text("name")?.or_else(|| slug.clone()) else {
        return Ok(None);
    };
    let id = match slug {
        Some(slug) => slug,
        None => row.get::<_, i64>("id")?.to_string(),
    };
    Ok(Some(game(Store::Lutris, &id, &name, text("directory")?)))
}
