//! The hand-picked catalogue, `catalogue/games.json`.
#![allow(dead_code)]

use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Catalogue {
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

/// The copy built into the app.
pub fn builtin() -> Catalogue {
    serde_json::from_str(include_str!("../../catalogue/games.json")).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn builtin_catalogue_parses() {
        let catalogue = super::builtin();
        assert_eq!(catalogue.version, 1);
        assert!(!catalogue.games.is_empty());
    }
}
