//! Matches installed games to the catalogue and the Nexus Mods list.

use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use unicode_normalization::UnicodeNormalization;

use crate::catalogue::{safe_url, Catalogue, CatalogueGame};
use crate::lists::NexusIndex;
use crate::model::{InstalledGame, LinkKind, ModLink, Store};

const NEXUS: &str = "Nexus Mods";
const MODDB: &str = "ModDB";
const WORKSHOP: &str = "Steam Workshop";

const EDITIONS: [&str; 8] = [
    "game of the year edition",
    "goty edition",
    "goty",
    "definitive edition",
    "complete edition",
    "deluxe edition",
    "ultimate edition",
    "gold edition",
];

pub fn normalise(name: &str) -> String {
    let folded: String = name
        .nfd()
        // Latin accents only: other scripts' marks change the letter.
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .nfc()
        .collect();
    let spaced: String = folded
        .chars()
        .filter(|c| !"™®©".contains(*c))
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The normalised name without its edition words, if it had any.
pub fn strip_edition(normalised: &str) -> Option<String> {
    EDITIONS.iter().find_map(|edition| {
        let rest = normalised.strip_suffix(edition)?.strip_suffix(' ')?;
        Some(rest.to_string())
    })
}

/// The catalogue entry for a game: by store id first, then by a unique name
/// that cannot also mean a remake.
fn catalogue_entry<'a>(
    game: &InstalledGame,
    catalogue: &'a Catalogue,
    nexus: &NexusIndex,
) -> Option<&'a CatalogueGame> {
    let by_id = game.store_id.as_ref().and_then(|id| {
        catalogue.games.iter().find(|entry| {
            let ids = match game.store {
                Store::Steam => &entry.steam_app_ids,
                Store::Gog => &entry.gog_ids,
                Store::Epic => &entry.epic_ids,
                Store::Lutris | Store::Manual => return false,
            };
            ids.contains(id)
        })
    });
    by_id.or_else(|| {
        let name = normalise(&game.name);
        if name.is_empty() || nexus.is_ambiguous(&name) {
            return None;
        }
        let mut named = catalogue.games.iter().filter(|entry| {
            std::iter::once(&entry.name)
                .chain(&entry.aliases)
                .any(|other| normalise(other) == name)
        });
        let first = named.next()?;
        named.next().is_none().then_some(first)
    })
}

/// The confirmed Nexus Mods domain and mod count, if there is one.
fn nexus_match(
    game: &InstalledGame,
    entry: Option<&CatalogueGame>,
    nexus: &NexusIndex,
) -> Option<(String, Option<u64>)> {
    if let Some(domain) = entry.and_then(|e| e.nexus_domain.as_deref()) {
        return match nexus.by_domain(domain) {
            Some(found) if found.mods == 0 => None,
            Some(found) => Some((found.domain.clone(), Some(found.mods))),
            // Hand-checked, so still good without the Nexus list.
            None => Some((domain.to_string(), None)),
        };
    }
    let found = nexus.by_name(&normalise(&game.name))?;
    (found.mods > 0).then(|| (found.domain.clone(), Some(found.mods)))
}

fn link(kind: LinkKind, site: &str, title: String, url: String) -> ModLink {
    ModLink {
        kind,
        site: site.to_string(),
        title,
        description: None,
        url,
        mod_count: None,
    }
}

fn host(url: &str) -> String {
    safe_url(url)
        .and_then(|u| {
            u.host_str()
                .map(|h| h.trim_start_matches("www.").to_string())
        })
        .unwrap_or_default()
}

pub fn links_for(game: &InstalledGame, catalogue: &Catalogue, nexus: &NexusIndex) -> Vec<ModLink> {
    let entry = catalogue_entry(game, catalogue, nexus);
    let mut links: Vec<ModLink> = entry
        .into_iter()
        .flat_map(|e| &e.standout_mods)
        .map(|m| ModLink {
            description: Some(m.description.clone()),
            ..link(
                LinkKind::Standout,
                &host(&m.url),
                m.name.clone(),
                m.url.clone(),
            )
        })
        .collect();

    let mut sites: Vec<ModLink> = entry
        .into_iter()
        .flat_map(|e| &e.sites)
        .map(|s| link(LinkKind::Site, &s.site, s.site.clone(), s.url.clone()))
        .collect();
    let has = |sites: &[ModLink], domain: &str| sites.iter().any(|l| host(&l.url) == domain);

    if let Some((domain, mods)) = nexus_match(game, entry, nexus) {
        if !has(&sites, "nexusmods.com") {
            let url = format!("https://www.nexusmods.com/{domain}");
            sites.push(ModLink {
                description: Some("Works with Vortex".to_string()),
                mod_count: mods,
                ..link(LinkKind::Site, NEXUS, NEXUS.to_string(), url)
            });
        }
    }

    // Only digits go into a Workshop URL.
    let app_id = game.store_id.as_deref().filter(|id| {
        game.store == Store::Steam && !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())
    });
    let workshop = app_id.map(|id| format!("https://steamcommunity.com/app/{id}/workshop/"));
    let has_workshop = sites.iter().any(|l| l.url.contains("/workshop"));
    if let Some(url) = workshop
        .as_ref()
        .filter(|_| game.has_workshop_data && !has_workshop)
    {
        sites.push(link(
            LinkKind::Site,
            WORKSHOP,
            WORKSHOP.to_string(),
            url.clone(),
        ));
    }

    let query = game.name.replace(['™', '®', '©'], "");
    let query = utf8_percent_encode(query.trim(), NON_ALPHANUMERIC);
    let mut searches = Vec::new();
    let mut search = |site: &str, title: String, url: String| {
        searches.push(link(LinkKind::Search, site, title, url));
    };
    if !has(&sites, "nexusmods.com") {
        search(
            NEXUS,
            format!("Search {NEXUS}"),
            format!("https://www.nexusmods.com/search?keyword={query}"),
        );
    }
    if !has(&sites, "moddb.com") {
        search(
            MODDB,
            format!("Search {MODDB}"),
            format!("https://www.moddb.com/games?filter=t&kw={query}"),
        );
    }
    if let Some(url) = workshop.filter(|_| !sites.iter().any(|l| l.url.contains("/workshop"))) {
        search(WORKSHOP, format!("Check {WORKSHOP}"), url);
    }

    links.extend(sites);
    links.extend(searches);
    links
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue;
    use crate::lists::parse_nexus;
    use crate::model::{LinkKind, Store};

    fn game(store: Store, id: Option<&str>, name: &str) -> InstalledGame {
        InstalledGame {
            id: "x".into(),
            name: name.into(),
            store,
            store_id: id.map(Into::into),
            install_dir: None,
            launcher: None,
            has_workshop_data: false,
        }
    }

    fn nexus(games: &[(&str, &str, u64)]) -> NexusIndex {
        let list: Vec<_> = games
            .iter()
            .map(|(n, d, m)| serde_json::json!({"name": n, "domain_name": d, "mods": m}))
            .collect();
        parse_nexus(&serde_json::to_vec(&list).unwrap()).unwrap()
    }

    fn sample() -> NexusIndex {
        nexus(&[
            ("Doom", "doom", 10),
            ("Doom II", "doom2", 20),
            ("Skyrim", "skyrim", 30),
            ("Skyrim Special Edition", "skyrimspecialedition", 40),
            ("Fallout 3", "fallout3", 50),
            ("Skyrim (Switch)", "skyrimswitch", 5),
            ("Pikmin 2 (Switch)", "pikmin2", 5),
            ("Twin", "twin", 5),
            ("TWIN!", "twin2", 5),
            ("Empty", "empty", 0),
        ])
    }

    fn confirmed(links: &[ModLink]) -> Vec<&str> {
        links
            .iter()
            .filter(|l| l.kind == LinkKind::Site)
            .map(|l| l.url.as_str())
            .collect()
    }

    fn manual(name: &str) -> Vec<ModLink> {
        links_for(
            &game(Store::Manual, None, name),
            &Catalogue::default(),
            &sample(),
        )
    }

    #[test]
    fn normalises_names() {
        assert_eq!(normalise("  Pokémon™:  Let's-Go® © "), "pokemon let s go");
        assert_eq!(normalise("ゲーム"), "ゲーム");
        assert_eq!(normalise("!!!"), "");
    }

    #[test]
    fn strips_only_listed_editions() {
        for edition in [
            "Game of the Year Edition",
            "GOTY Edition",
            "GOTY",
            "Definitive Edition",
            "Complete Edition",
            "Deluxe Edition",
            "Ultimate Edition",
            "Gold Edition",
        ] {
            let name = normalise(&format!("Fallout 3 - {edition}"));
            assert_eq!(
                strip_edition(&name).as_deref(),
                Some("fallout 3"),
                "{edition}"
            );
        }
        assert_eq!(strip_edition("skyrim special edition"), None);
        assert_eq!(strip_edition("goty"), None);
        assert_eq!(strip_edition("marigold edition"), None);
    }

    #[test]
    fn near_names_never_cross_match() {
        assert_eq!(
            confirmed(&manual("Doom")),
            ["https://www.nexusmods.com/doom"]
        );
        assert_eq!(
            confirmed(&manual("DOOM II")),
            ["https://www.nexusmods.com/doom2"]
        );
        assert_eq!(
            confirmed(&manual("Skyrim")),
            ["https://www.nexusmods.com/skyrim"]
        );
        assert_eq!(
            confirmed(&manual("Skyrim Special Edition")),
            ["https://www.nexusmods.com/skyrimspecialedition"]
        );
        assert!(confirmed(&manual("Doom III")).is_empty());
        assert!(confirmed(&manual("Skyrim Anniversary Edition")).is_empty());
    }

    #[test]
    fn edition_fallback_needs_one_candidate() {
        assert_eq!(
            confirmed(&manual("Fallout 3: Game of the Year Edition")),
            ["https://www.nexusmods.com/fallout3"]
        );
        let two = nexus(&[("A GOTY", "a1", 1), ("A Gold Edition", "a2", 1)]);
        let g = game(Store::Manual, None, "A Deluxe Edition");
        assert!(confirmed(&links_for(&g, &Catalogue::default(), &two)).is_empty());
    }

    #[test]
    fn ambiguous_console_and_empty_games_are_not_confirmed() {
        for name in ["Twin", "Skyrim (Switch)", "Pikmin 2 (Switch)", "Empty"] {
            assert!(confirmed(&manual(name)).is_empty(), "{name}");
        }
    }

    #[test]
    fn store_id_beats_name() {
        let g = game(Store::Steam, Some("489830"), "Skyrim");
        let links = links_for(&g, &catalogue::builtin(), &sample());
        assert_eq!(
            confirmed(&links),
            ["https://www.nexusmods.com/skyrimspecialedition"]
        );
        let g = game(Store::Steam, Some("72850"), "Skyrim Special Edition");
        let links = links_for(&g, &catalogue::builtin(), &sample());
        assert!(confirmed(&links).contains(&"https://www.nexusmods.com/skyrim"));
        assert!(!confirmed(&links).iter().any(|u| u.contains("special")));
    }

    #[test]
    fn orders_links_and_searches_only_where_unconfirmed() {
        let g = game(Store::Steam, Some("377160"), "Fallout 4");
        let links = links_for(&g, &catalogue::builtin(), &NexusIndex::default());
        let kinds: Vec<_> = links.iter().map(|l| (l.kind, l.site.as_str())).collect();
        assert_eq!(
            kinds,
            [
                (LinkKind::Standout, "fallout4london.com"),
                (LinkKind::Site, "ModDB"),
                (LinkKind::Site, "Nexus Mods"),
                (LinkKind::Search, "Steam Workshop"),
            ]
        );
        assert_eq!(links[2].description.as_deref(), Some("Works with Vortex"));
        assert_eq!(links[3].title, "Check Steam Workshop");
        assert_eq!(
            links[3].url,
            "https://steamcommunity.com/app/377160/workshop/"
        );
    }

    #[test]
    fn searches_are_encoded_and_labelled() {
        let links = manual("A & B? #1™");
        let urls: Vec<_> = links.iter().map(|l| l.url.as_str()).collect();
        assert_eq!(
            urls,
            [
                "https://www.nexusmods.com/search?keyword=A%20%26%20B%3F%20%231",
                "https://www.moddb.com/games?filter=t&kw=A%20%26%20B%3F%20%231",
            ]
        );
        assert!(links
            .iter()
            .all(|l| l.kind == LinkKind::Search && l.title.starts_with("Search ")));
    }

    #[test]
    fn local_workshop_data_confirms_workshop_once() {
        let mut g = game(Store::Steam, Some("220"), "Half-Life 2");
        g.has_workshop_data = true;
        let links = links_for(&g, &catalogue::builtin(), &sample());
        assert_eq!(
            links.iter().filter(|l| l.site == "Steam Workshop").count(),
            1
        );
        let links = links_for(&g, &Catalogue::default(), &sample());
        assert!(confirmed(&links).contains(&"https://steamcommunity.com/app/220/workshop/"));
        let found = manual("Doom");
        assert_eq!(found[0].mod_count, Some(10));
    }

    fn remakes() -> NexusIndex {
        nexus(&[
            ("Resident Evil 4", "residentevil4", 10),
            ("Resident Evil 4 (2023)", "residentevil42023", 20),
            ("Prey", "prey", 10),
            ("Prey 2017", "prey2017", 20),
            (
                "Stronghold Definitive Edition",
                "strongholddefinitiveedition",
                5,
            ),
        ])
    }

    fn catalogued(games: serde_json::Value) -> Catalogue {
        let json = serde_json::json!({"version": 1, "games": games});
        catalogue::parse(&serde_json::to_vec(&json).unwrap()).unwrap()
    }

    #[test]
    fn a_year_suffixed_twin_makes_the_name_ambiguous() {
        for name in [
            "Resident Evil 4",
            "Prey",
            "Prey GOTY",
            "Resident Evil 4 Gold Edition",
        ] {
            let g = game(Store::Steam, Some("1"), name);
            let links = links_for(&g, &Catalogue::default(), &remakes());
            assert!(confirmed(&links).is_empty(), "{name}");
        }
        let g = game(Store::Manual, None, "Resident Evil 4 (2023)");
        let links = links_for(&g, &Catalogue::default(), &remakes());
        assert_eq!(
            confirmed(&links),
            ["https://www.nexusmods.com/residentevil42023"]
        );
    }

    #[test]
    fn nexus_names_keep_their_edition_words() {
        let g = game(Store::Manual, None, "Stronghold");
        let links = links_for(&g, &Catalogue::default(), &remakes());
        assert!(confirmed(&links).is_empty());
    }

    #[test]
    fn a_name_only_catalogue_match_adds_nothing_to_an_ambiguous_name() {
        let catalogue = catalogued(serde_json::json!([{
            "name": "Resident Evil 4", "steamAppIds": ["254700"],
            "nexusDomain": "residentevil4",
            "sites": [{"site": "S", "url": "https://s.example/"}],
            "standoutMods": [{"name": "m", "description": "d", "url": "https://m.example/"}]
        }]));
        for (store, id) in [
            (Store::Steam, Some("2050650")),
            (Store::Gog, Some("7")),
            (Store::Manual, None),
        ] {
            let links = links_for(&game(store, id, "Resident Evil 4"), &catalogue, &remakes());
            assert!(
                links.iter().all(|l| l.kind == LinkKind::Search),
                "{store:?}"
            );
        }
        let g = game(Store::Steam, Some("254700"), "Resident Evil 4");
        let links = links_for(&g, &catalogue, &remakes());
        assert!(confirmed(&links).contains(&"https://www.nexusmods.com/residentevil4"));
    }

    #[test]
    fn catalogue_entries_may_share_a_name() {
        let catalogue = catalogued(serde_json::json!([
            {"name": "Dead Space", "steamAppIds": ["17470"], "nexusDomain": "deadspace"},
            {"name": "Dead Space", "steamAppIds": ["1693980"], "nexusDomain": "deadspace2023"}
        ]));
        let none = NexusIndex::default();
        for (id, domain) in [("17470", "deadspace"), ("1693980", "deadspace2023")] {
            let g = game(Store::Steam, Some(id), "Dead Space");
            let url = format!("https://www.nexusmods.com/{domain}");
            assert_eq!(confirmed(&links_for(&g, &catalogue, &none)), [url.as_str()]);
        }
        let g = game(Store::Manual, None, "Dead Space");
        assert!(confirmed(&links_for(&g, &catalogue, &none)).is_empty());
    }
}
