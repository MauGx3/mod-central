//! Downloads and caches the two game lists.

use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::catalogue::{self, valid_domain, Catalogue};
use crate::matching::{normalise, strip_edition};

pub const NEXUS_URL: &str = "https://data.nexusmods.com/file/nexus-data/games.json";
pub const CATALOGUE_URL: &str =
    "https://raw.githubusercontent.com/MauGx3/mod-central/main/catalogue/games.json";

const NEXUS_FILE: &str = "nexus-games.json";
const CATALOGUE_FILE: &str = "catalogue.json";
const MAX_AGE: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_BYTES: u64 = 20 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug)]
pub struct NexusGame {
    pub domain: String,
    pub mods: u64,
}

/// The Nexus Mods games list, indexed for matching.
#[derive(Debug, Default)]
pub struct NexusIndex {
    /// Keyed by lowercase domain.
    games: HashMap<String, NexusGame>,
    /// Normalised name to domain keys, console entries left out.
    names: HashMap<String, Vec<String>>,
    /// Names that also appear with a year after them, as remakes do.
    remakes: HashSet<String>,
}

impl NexusIndex {
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.games.len()
    }

    pub fn by_domain(&self, domain: &str) -> Option<&NexusGame> {
        self.games.get(&domain.to_ascii_lowercase())
    }

    /// Whether this normalised name, or its short form when the list lacks the
    /// full one, could mean either a game or its remake.
    pub fn is_ambiguous(&self, name: &str) -> bool {
        let short = strip_edition(name).filter(|_| !self.names.contains_key(name));
        self.remakes.contains(short.as_deref().unwrap_or(name))
    }

    /// The one game with this normalised name, or else with this name once
    /// edition words are removed from it. Never a guess between two.
    pub fn by_name(&self, name: &str) -> Option<&NexusGame> {
        if self.is_ambiguous(name) {
            return None;
        }
        let domains = self
            .names
            .get(name)
            .or_else(|| self.names.get(&strip_edition(name)?))?;
        match domains.as_slice() {
            [domain] => self.games.get(domain),
            _ => None,
        }
    }

    fn insert(&mut self, name: &str, domain: &str, mods: u64) {
        let key = domain.to_ascii_lowercase();
        let game = NexusGame {
            domain: domain.to_string(),
            mods,
        };
        if self.games.insert(key.clone(), game).is_some() {
            return;
        }
        let name = normalise(name);
        if let Some((base, year)) = name.rsplit_once(' ') {
            if is_year(year) {
                self.remakes.insert(base.to_string());
            }
        }
        let console = name.split(' ').any(|word| {
            matches!(
                word,
                "switch" | "playstation" | "xbox" | "ps3" | "ps4" | "ps5"
            )
        });
        if name.is_empty() || console {
            return;
        }
        self.names.entry(name).or_default().push(key);
    }
}

fn is_year(word: &str) -> bool {
    word.len() == 4
        && (word.starts_with("19") || word.starts_with("20"))
        && word.bytes().all(|b| b.is_ascii_digit())
}

/// Reads the Nexus list, skipping malformed records.
pub fn parse_nexus(bytes: &[u8]) -> Result<NexusIndex, String> {
    let records: Vec<Value> = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let mut index = NexusIndex::default();
    for record in &records {
        let name = record.get("name").and_then(Value::as_str);
        let domain = record.get("domain_name").and_then(Value::as_str);
        let mods = record.get("mods").and_then(Value::as_u64);
        if let (Some(name), Some(domain), Some(mods)) = (name, domain, mods) {
            if valid_domain(domain) {
                index.insert(name, domain, mods);
            }
        }
    }
    if index.games.is_empty() {
        return Err("the list has no usable games".into());
    }
    Ok(index)
}

/// GETs a list over `https`, redirects included. Proxies come from the environment.
pub fn download(url: &str) -> Result<Vec<u8>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .timeout_global(Some(TIMEOUT))
        .build()
        .into();
    let mut response = agent
        .get(url)
        .header("Application-Name", "Mod Central")
        .header("Application-Version", env!("CARGO_PKG_VERSION"))
        .call()
        .map_err(|e| e.to_string())?;
    response
        .body_mut()
        .with_config()
        .limit(MAX_BYTES)
        .read_to_vec()
        .map_err(|e| e.to_string())
}

/// Replaces a file in one step, so readers never see half of it.
pub fn write_atomically(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut temp = path.as_os_str().to_owned();
    let number = COUNTER.fetch_add(1, Ordering::Relaxed);
    temp.push(format!(".{}-{number}.tmp", std::process::id()));
    let result = std::fs::File::create(&temp)
        .and_then(|mut file| {
            file.write_all(bytes)?;
            file.sync_all()
        })
        .and_then(|()| std::fs::rename(&temp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result
}

/// A cached list and when it was saved, if it is there and still readable.
fn cached<T>(path: &Path, parse: fn(&[u8]) -> Result<T, String>) -> Option<(T, SystemTime)> {
    let meta = std::fs::metadata(path).ok()?;
    if meta.len() > MAX_BYTES {
        return None;
    }
    let value = parse(&std::fs::read(path).ok()?).ok()?;
    Some((value, meta.modified().ok()?))
}

fn update<T>(
    path: &Path,
    url: &str,
    force: bool,
    parse: fn(&[u8]) -> Result<T, String>,
    fetch: &dyn Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<(), String> {
    let fresh = cached(path, parse)
        .is_some_and(|(_, saved)| saved.elapsed().is_ok_and(|age| age < MAX_AGE));
    if fresh && !force {
        return Ok(());
    }
    let bytes = fetch(url)?;
    parse(&bytes)?;
    write_atomically(path, &bytes).map_err(|e| e.to_string())
}

/// Updates whichever lists are due. Returns what to tell the user on failure.
pub fn refresh(
    dir: &Path,
    force: bool,
    fetch: &dyn Fn(&str) -> Result<Vec<u8>, String>,
) -> Option<String> {
    let nexus = update(&dir.join(NEXUS_FILE), NEXUS_URL, force, parse_nexus, fetch);
    let catalogue = update(
        &dir.join(CATALOGUE_FILE),
        CATALOGUE_URL,
        force,
        catalogue::parse,
        fetch,
    );
    let message = match (nexus.is_err(), catalogue.is_err()) {
        (false, false) => return None,
        (true, true) => {
            "Could not update the game lists. Check your internet connection and try again. \
             Saved and built-in copies are used where available."
        }
        (true, false) => {
            "Could not update the Nexus Mods list. The last saved copy is used, if there is one."
        }
        (false, true) => {
            "Could not update the mod catalogue. The last saved or built-in copy is used."
        }
    };
    Some(message.to_string())
}

pub struct Lists {
    pub catalogue: Catalogue,
    pub nexus: NexusIndex,
    pub nexus_updated_at: Option<u64>,
    pub catalogue_updated_at: Option<u64>,
}

/// The cached lists, without any network use.
pub fn load(dir: &Path) -> Lists {
    let seconds = |time: SystemTime| time.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs());
    let (nexus, nexus_saved) = cached(&dir.join(NEXUS_FILE), parse_nexus).unzip();
    let (catalogue, catalogue_saved) = cached(&dir.join(CATALOGUE_FILE), catalogue::parse).unzip();
    Lists {
        catalogue: catalogue.unwrap_or_else(catalogue::builtin),
        nexus: nexus.unwrap_or_default(),
        nexus_updated_at: nexus_saved.and_then(seconds),
        catalogue_updated_at: catalogue_saved.and_then(seconds),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEXUS: &[u8] = br#"[
        {"name":"Morrowind","domain_name":"morrowind","mods":5,"nexusmods_url":"https://evil.example"},
        {"name":"Gate","domain_name":"steins;gateelite","mods":1},
        {"name":"Bad","domain_name":"a/../b","mods":1},
        {"name":"Bad2","domain_name":"..","mods":1},
        {"name":7}, "junk"]"#;
    const CATALOGUE: &[u8] = br#"{"version":1,"games":[{"name":"Remote"}]}"#;
    const HTML: &[u8] = b"<html>Sign in to the wifi</html>";

    fn good(url: &str) -> Result<Vec<u8>, String> {
        Ok(if url == NEXUS_URL { NEXUS } else { CATALOGUE }.to_vec())
    }

    #[test]
    fn skips_malformed_nexus_records() {
        let index = parse_nexus(NEXUS).unwrap();
        assert_eq!(index.len(), 2);
        assert!(parse_nexus(HTML).is_err());
        assert!(parse_nexus(b"[]").is_err());
        assert!(parse_nexus(br#"[{"name":"x"}]"#).is_err());
    }

    #[test]
    fn downloads_then_waits_a_day_unless_forced() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(refresh(dir.path(), false, &good), None);
        let calls = std::cell::Cell::new(0);
        let counting = |url: &str| {
            calls.set(calls.get() + 1);
            good(url)
        };
        refresh(dir.path(), false, &counting);
        assert_eq!(calls.get(), 0);
        refresh(dir.path(), true, &counting);
        assert_eq!(calls.get(), 2);

        let old = SystemTime::now() - Duration::from_secs(25 * 60 * 60);
        for name in [NEXUS_FILE, CATALOGUE_FILE] {
            let file = std::fs::File::options()
                .write(true)
                .open(dir.path().join(name));
            file.unwrap().set_modified(old).unwrap();
        }
        refresh(dir.path(), false, &counting);
        assert_eq!(calls.get(), 4);
    }

    #[test]
    fn captive_portal_keeps_the_cache() {
        let dir = tempfile::tempdir().unwrap();
        refresh(dir.path(), false, &good);
        let message = refresh(dir.path(), true, &|_| Ok(HTML.to_vec())).unwrap();
        assert!(message.starts_with("Could not update the game lists."));
        let lists = load(dir.path());
        assert_eq!(lists.nexus.len(), 2);
        assert_eq!(lists.catalogue.games[0].name, "Remote");
        assert!(lists.nexus_updated_at.is_some() && lists.catalogue_updated_at.is_some());
    }

    #[test]
    fn one_failure_names_the_list() {
        let dir = tempfile::tempdir().unwrap();
        let message = refresh(dir.path(), false, &|url| {
            if url == NEXUS_URL {
                Err("offline".into())
            } else {
                good(url)
            }
        });
        assert!(message.unwrap().contains("Nexus Mods list"));
    }

    #[test]
    fn missing_or_corrupt_cache_uses_the_builtin_catalogue() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(CATALOGUE_FILE), "{broken").unwrap();
        std::fs::write(dir.path().join(NEXUS_FILE), "{broken").unwrap();
        let lists = load(dir.path());
        assert!(lists.catalogue.games.len() > 20);
        assert_eq!(lists.catalogue_updated_at, None);
        assert_eq!(lists.nexus_updated_at, None);
        // A fresh but corrupt cache is downloaded again.
        refresh(dir.path(), false, &good);
        assert_eq!(load(dir.path()).nexus.len(), 2);
    }

    #[test]
    fn http_is_refused_without_connecting() {
        assert!(download("http://127.0.0.1:1/")
            .unwrap_err()
            .contains("https"));
    }
}
