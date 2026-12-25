//! The hand-picked catalogue, `catalogue/games.json`.

use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;
use url::Url;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Catalogue {
    #[allow(dead_code)] // Checked while parsing.
    pub version: u32,
    pub games: Vec<CatalogueGame>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CatalogueGame {
    pub name: String,
    pub aliases: Vec<String>,
    pub steam_app_ids: Vec<String>,
    pub gog_ids: Vec<String>,
    pub epic_ids: Vec<String>,
    pub nexus_domain: Option<String>,
    pub sites: Vec<Site>,
    pub standout_mods: Vec<StandoutMod>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Site {
    pub site: String,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StandoutMod {
    pub name: String,
    pub description: String,
    pub url: String,
}

/// An `https` URL with a host and no credentials, the only kind the app opens.
pub fn safe_url(text: &str) -> Option<Url> {
    let url = Url::parse(text).ok()?;
    let safe = url.scheme() == "https"
        && url.host_str().is_some_and(|host| !host.is_empty())
        && url.username().is_empty()
        && url.password().is_none();
    safe.then_some(url)
}

/// A Nexus Mods domain name that is safe to put in a URL path.
pub fn valid_domain(domain: &str) -> bool {
    domain.chars().any(|c| c.is_ascii_alphanumeric())
        && !domain.contains("..")
        && domain
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.;'".contains(c))
}

/// Reads a catalogue, skipping malformed games and dropping bad links.
pub fn parse(bytes: &[u8]) -> Result<Catalogue, String> {
    #[derive(Deserialize)]
    struct Raw {
        version: u32,
        games: Vec<Value>,
    }
    let raw: Raw = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if raw.version != 1 {
        return Err(format!("unsupported catalogue version {}", raw.version));
    }
    let games: Vec<CatalogueGame> = raw.games.into_iter().filter_map(game).collect();
    if games.is_empty() {
        return Err("the catalogue has no usable games".into());
    }
    Ok(Catalogue {
        version: raw.version,
        games,
    })
}

/// One game. A bad link costs only that link, not the game.
fn game(mut value: Value) -> Option<CatalogueGame> {
    let object = value.as_object_mut()?;
    let sites: Vec<Site> = take_list(object.remove("sites"));
    let mods: Vec<StandoutMod> = take_list(object.remove("standoutMods"));
    let mut game: CatalogueGame = serde_json::from_value(value).ok()?;
    if game.name.trim().is_empty() {
        return None;
    }
    game.nexus_domain = game.nexus_domain.filter(|d| valid_domain(d));
    game.sites = sites
        .into_iter()
        .filter(|s| safe_url(&s.url).is_some())
        .collect();
    game.standout_mods = mods
        .into_iter()
        .filter(|m| safe_url(&m.url).is_some())
        .collect();
    Some(game)
}

fn take_list<T: DeserializeOwned>(value: Option<Value>) -> Vec<T> {
    let Some(Value::Array(items)) = value else {
        return Vec::new();
    };
    items
        .into_iter()
        .filter_map(|item| serde_json::from_value(item).ok())
        .collect()
}

/// The copy built into the app.
pub fn builtin() -> Catalogue {
    parse(include_str!("../../catalogue/games.json").as_bytes()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_catalogue_parses() {
        let catalogue = builtin();
        assert_eq!(catalogue.version, 1);
        assert!(catalogue.games.len() > 20);
    }

    #[test]
    fn accepts_only_plain_https() {
        assert!(safe_url("https://example.com/a?b=c").is_some());
        for bad in [
            "http://example.com",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "https://user@example.com",
            "https://user:pw@example.com",
            "nonsense",
        ] {
            assert!(safe_url(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn drops_bad_links_and_records() {
        let json = br#"{"version":1,"games":[
            {"name":"A","nexusDomain":"../x","sites":[{"site":"S","url":"http://a.com"}],
             "standoutMods":[{"name":"m","description":"d","url":"https://ok.com/"},
                             {"name":"n","description":"d","url":"ftp://no"}]},
            {"name":5}, {"aliases":[]}]}"#;
        let catalogue = parse(json).unwrap();
        assert_eq!(catalogue.games.len(), 1);
        assert!(catalogue.games[0].sites.is_empty());
        assert_eq!(catalogue.games[0].standout_mods.len(), 1);
        assert_eq!(catalogue.games[0].nexus_domain, None);
    }

    #[test]
    fn rejects_other_versions_and_empty_lists() {
        assert!(parse(br#"{"version":2,"games":[{"name":"A"}]}"#).is_err());
        assert!(parse(br#"{"version":1,"games":[]}"#).is_err());
        assert!(parse(b"<html></html>").is_err());
    }
}
