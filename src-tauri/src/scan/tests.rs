use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use super::{epic, gog, heroic, lutris, steam};
use crate::model::{ScanResult, Store};

fn put(path: PathBuf, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn names(result: &ScanResult) -> Vec<&str> {
    let mut names: Vec<_> = result.games.iter().map(|g| g.name.as_str()).collect();
    names.sort_unstable();
    names
}

fn assert_one_warning(result: &ScanResult, source: &str) {
    assert_eq!(result.warnings.len(), 1, "{:?}", result.warnings);
    assert_eq!(result.warnings[0].source, source);
    let message = &result.warnings[0].message;
    assert!(
        !message.contains("Error") && !message.contains('\n'),
        "{message}"
    );
}

fn assert_silent(result: ScanResult) {
    assert_eq!(result, ScanResult::default());
}

fn manifest(library: &Path, id: u32, name: &str, flags: u32) {
    put(
        library.join(format!("steamapps/appmanifest_{id}.acf")),
        &format!(
            "\"AppState\"\n{{\n\"appid\" \"{id}\"\n\"name\" \"{name}\"\n\"StateFlags\" \"{flags}\"\n\"installdir\" \"{name}\"\n}}\n"
        ),
    );
}

fn library_folders(root: &Path, libraries: &[&Path]) {
    let entries: String = libraries
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let path = path.to_str().unwrap().replace('\\', "\\\\");
            format!("\"{i}\"\n{{\n\"path\" \"{path}\"\n}}\n")
        })
        .collect();
    put(
        root.join("steamapps/libraryfolders.vdf"),
        &format!("\"libraryfolders\"\n{{\n{entries}}}\n"),
    );
}

#[test]
fn steam_reads_all_libraries_and_skips_tools_and_partial_installs() {
    let (root, other) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    library_folders(
        root.path(),
        &[root.path(), other.path(), &root.path().join("unplugged")],
    );
    manifest(root.path(), 377160, "Fallout 4", 4);
    manifest(root.path(), 228980, "Steamworks Common Redistributables", 4);
    manifest(root.path(), 1493710, "Proton Experimental", 4);
    manifest(root.path(), 1628350, "Steam Linux Runtime 3.0 (sniper)", 4);
    manifest(root.path(), 250820, "SteamVR", 4);
    manifest(root.path(), 1, "Still downloading", 1026);
    manifest(other.path(), 2, "Update pending ü 日本", 6);
    manifest(other.path(), 3, "Proton Pulse", 4);
    manifest(other.path(), 3086180, "Proton Voice Files", 4);
    put(
        other.path().join("steamapps/workshop/appworkshop_2.acf"),
        "x",
    );

    let result = steam::scan(&[root.path().into()]);

    assert_eq!(
        names(&result),
        ["Fallout 4", "Proton Pulse", "Update pending ü 日本"]
    );
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    let game = result.games.iter().find(|g| g.id == "steam:2").unwrap();
    assert!(game.has_workshop_data);
    assert_eq!(game.store, Store::Steam);
    assert_eq!(game.store_id.as_deref(), Some("2"));
    let dir = other
        .path()
        .join("steamapps")
        .join("common")
        .join("Update pending ü 日本");
    assert_eq!(game.install_dir.as_deref(), dir.to_str());
    assert!(
        !result
            .games
            .iter()
            .find(|g| g.id == "steam:3")
            .unwrap()
            .has_workshop_data
    );
}

#[test]
fn steam_missing_is_silent() {
    let root = TempDir::new().unwrap();
    assert_silent(steam::scan(&[root.path().join("nope")]));
    assert_silent(steam::scan(&[root.path().into()]));
}

#[test]
fn steam_corrupt_files_give_one_warning_and_keep_the_rest() {
    let root = TempDir::new().unwrap();
    put(
        root.path().join("steamapps/libraryfolders.vdf"),
        "\"libraryfolders\" {",
    );
    manifest(root.path(), 10, "Good", 4);
    put(root.path().join("steamapps/appmanifest_11.acf"), "");
    put(
        root.path().join("steamapps/appmanifest_12.acf"),
        "\"AppState\" {",
    );

    let result = steam::scan(&[root.path().into()]);

    assert_eq!(names(&result), ["Good"]);
    assert_one_warning(&result, "Steam");
}

#[cfg(unix)]
#[test]
fn steam_symlinked_roots_do_not_duplicate() {
    let home = TempDir::new().unwrap();
    let real = home.path().join("share/Steam");
    manifest(&real, 10, "Once", 4);
    library_folders(&real, &[&real]);
    std::os::unix::fs::symlink("share", home.path().join("link")).unwrap();

    let result = steam::scan(&[home.path().join("link/Steam"), real]);

    assert_eq!(result.games.len(), 1);
}

#[test]
fn gog_reads_mac_bundles_and_skips_dlc() {
    let apps = TempDir::new().unwrap();
    let resources = apps.path().join("Witcher.app/Contents/Resources");
    put(
        resources.join("goggame-1.info"),
        "\u{feff}{\"gameId\":\"1\",\"rootGameId\":\"1\",\"name\":\"Wiedźmin\"}",
    );
    put(
        resources.join("goggame-2.info"),
        r#"{"gameId":"2","rootGameId":"1","name":"Some DLC"}"#,
    );
    put(apps.path().join("Other.app/Contents/Info.plist"), "x");

    let result = gog::scan(&[apps.path().into()]);

    assert_eq!(names(&result), ["Wiedźmin"]);
    assert!(result.warnings.is_empty());
    assert_eq!(result.games[0].id, "gog:1");
    assert_eq!(result.games[0].store, Store::Gog);
    assert_eq!(
        result.games[0].install_dir.as_deref(),
        apps.path().join("Witcher.app").to_str()
    );
}

#[test]
fn gog_missing_is_silent_and_corrupt_warns_once() {
    let apps = TempDir::new().unwrap();
    assert_silent(gog::scan(&[apps.path().join("nope")]));
    assert_silent(gog::scan(&[apps.path().into()]));
    put(
        apps.path().join("A.app/Contents/Resources/goggame-1.info"),
        "{",
    );
    put(
        apps.path().join("B.app/Contents/Resources/goggame-2.info"),
        "[]",
    );
    put(
        apps.path().join("C.app/Contents/Resources/goggame-3.info"),
        r#"{"gameId":"3","name":"Fine"}"#,
    );

    let result = gog::scan(&[apps.path().into()]);

    assert_eq!(names(&result), ["Fine"]);
    assert_one_warning(&result, "GOG");
}

#[test]
fn gog_registry_entries() {
    let base = TempDir::new().unwrap();
    let folder = |name: &str| {
        let path = base.path().join(name);
        fs::create_dir(&path).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let (z, unnamed) = (folder("Z"), folder("No Name"));
    put(base.path().join("file"), "x");
    let file = base.path().join("file").to_str().unwrap().to_owned();
    let gone = base.path().join("gone").to_str().unwrap().to_owned();
    let entry = |key: &str, pairs: &[(&str, &str)]| gog::RegistryEntry {
        key: key.into(),
        values: pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    };
    let games = gog::from_registry(&[
        entry(
            "1",
            &[("gameName", "Zaklinač"), ("gameID", "1"), ("path", &z)],
        ),
        entry(
            "2",
            &[("gameName", "DLC"), ("path", &z), ("dependsOn", "1")],
        ),
        entry("3", &[("path", &unnamed), ("dependsOn", "")]),
        entry("4", &[]),
        entry("5", &[("gameName", "Uninstalled"), ("path", &gone)]),
        entry("6", &[("gameName", "No path")]),
        entry("7", &[("gameName", "A file"), ("path", &file)]),
    ]);
    let found: Vec<_> = games
        .iter()
        .map(|g| (g.id.as_str(), g.name.as_str()))
        .collect();
    assert_eq!(found, [("gog:1", "Zaklinač"), ("gog:3", "No Name")]);
    assert_eq!(games[0].install_dir.as_deref(), Some(z.as_str()));
}

#[test]
fn epic_reads_games_only() {
    let dir = TempDir::new().unwrap();
    let installed = TempDir::new().unwrap();
    let location = |app: &str| installed.path().join(app).to_str().unwrap().to_owned();
    let item = |file: &str, app: &str, name: &str, extra: &str| {
        let path = location(app);
        fs::create_dir_all(&path).unwrap();
        let path = path.replace('\\', "\\\\");
        put(
            dir.path().join(file),
            &format!(
                r#"{{"AppName":"{app}","DisplayName":"{name}","InstallLocation":"{path}"{extra}}}"#
            ),
        );
    };
    item(
        "a.item",
        "a",
        "Álan Wake",
        r#","AppCategories":["public","games","applications"],"MainGameAppName":"a""#,
    );
    item(
        "b.item",
        "b",
        "Half done",
        r#","bIsIncompleteInstall":true"#,
    );
    item(
        "c.item",
        "c",
        "Editor",
        r#","AppCategories":["public","engines"]"#,
    );
    item("d.item", "d", "DLC", r#","MainGameAppName":"a""#);
    item("e.txt", "e", "Not a manifest", "");
    item("f.item", "f", "Uninstalled", "");
    fs::remove_dir(location("f")).unwrap();
    item("g.item", "g", "A file", "");
    fs::remove_dir(location("g")).unwrap();
    put(location("g").into(), "x");
    put(
        dir.path().join("h.item"),
        r#"{"AppName":"h","DisplayName":"No location"}"#,
    );

    let result = epic::scan(&[dir.path().into()]);

    assert_eq!(names(&result), ["Álan Wake"]);
    assert!(result.warnings.is_empty());
    assert_eq!(result.games[0].id, "epic:a");
    assert_eq!(result.games[0].store, Store::Epic);
    assert_eq!(result.games[0].install_dir, Some(location("a")));
    assert_eq!(result.games[0].launcher, None);
}

#[test]
fn epic_missing_is_silent_and_corrupt_warns_once() {
    let dir = TempDir::new().unwrap();
    assert_silent(epic::scan(&[dir.path().join("nope")]));
    put(dir.path().join("a.item"), "{\"AppName\":");
    put(dir.path().join("b.item"), "{}");
    let path = dir.path().to_str().unwrap().replace('\\', "\\\\");
    put(
        dir.path().join("c.item"),
        &format!(r#"{{"AppName":"c","DisplayName":"Fine","InstallLocation":"{path}"}}"#),
    );

    let result = epic::scan(&[dir.path().into()]);

    assert_eq!(names(&result), ["Fine"]);
    assert_one_warning(&result, "Epic");
}

#[test]
fn heroic_reads_epic_and_gog() {
    let root = TempDir::new().unwrap();
    put(
        root.path().join("legendaryConfig/legendary/installed.json"),
        r#"{"x":{"app_name":"x","title":"Contrôle","install_path":"/g/Control","is_dlc":false},
            "y":{"app_name":"y","title":"Extra","is_dlc":true}}"#,
    );
    put(
        root.path().join("gog_store/installed.json"),
        r#"{"installed":[
            {"appName":"1","install_path":"/g/one"},
            {"appName":"2","install_path":"C:\\Games\\Folder Name\\"},
            {"appName":"3","install_path":"/Applications/Mac Game.app"},
            {"appName":"4","install_path":"/g/dlc","is_dlc":true}]}"#,
    );
    put(
        root.path().join("store_cache/gog_library.json"),
        r#"{"games":[{"app_name":"1","title":"Cached Title"}]}"#,
    );

    // The same root twice must not duplicate anything.
    let result = heroic::scan(&[root.path().into(), root.path().into()]);

    assert_eq!(
        names(&result),
        ["Cached Title", "Contrôle", "Folder Name", "Mac Game"]
    );
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert!(result
        .games
        .iter()
        .all(|g| g.launcher.as_deref() == Some("Heroic")));
    assert!(result
        .games
        .iter()
        .any(|g| g.id == "epic:x" && g.store == Store::Epic));
    assert!(result
        .games
        .iter()
        .any(|g| g.id == "gog:1" && g.store == Store::Gog));
}

#[test]
fn heroic_missing_is_silent_and_corrupt_warns_once() {
    let root = TempDir::new().unwrap();
    assert_silent(heroic::scan(&[root.path().join("nope")]));
    put(
        root.path().join("legendaryConfig/legendary/installed.json"),
        "{",
    );
    put(root.path().join("store_cache/gog_library.json"), "{");
    put(
        root.path().join("gog_store/installed.json"),
        r#"{"installed":[{"appName":"1","install_path":"/g/Survivor"}, 5]}"#,
    );

    let result = heroic::scan(&[root.path().into()]);

    assert_eq!(names(&result), ["Survivor"]);
    assert_one_warning(&result, "Heroic");
}

fn database(root: &Path, rows: &str) {
    fs::create_dir_all(root).unwrap();
    let db = rusqlite::Connection::open(root.join("pga.db")).unwrap();
    db.execute_batch(&format!(
        "CREATE TABLE games (id INTEGER PRIMARY KEY, name TEXT, slug TEXT, runner TEXT,
         directory TEXT, installed INTEGER, service TEXT);
         INSERT INTO games (name, slug, runner, directory, installed, service) VALUES {rows};"
    ))
    .unwrap();
}

#[test]
fn lutris_reads_installed_non_steam_games() {
    let base = TempDir::new().unwrap();
    // Characters that need escaping in a database address.
    // Windows file names cannot hold "?".
    let root = base
        .path()
        .join(if cfg!(windows) { "a #% ü" } else { "a #?% ü" });
    database(
        &root,
        "('Éxito','exito','wine','/g/e',1,'gog'), ('Gone','gone','wine','',0,NULL),
         ('From Steam','s','linux','',1,'steam'), ('Steam runner','r','steam','',1,NULL),
         (NULL,NULL,NULL,NULL,1,NULL), ('No folder','nf','linux','',1,NULL)",
    );
    let before = fs::read(root.join("pga.db")).unwrap();

    let result = lutris::scan(std::slice::from_ref(&root));

    assert_eq!(names(&result), ["No folder", "Éxito"]);
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    let game = result.games.iter().find(|g| g.name == "Éxito").unwrap();
    assert_eq!(game.id, "lutris:exito");
    assert_eq!(game.store, Store::Lutris);
    assert_eq!(game.install_dir.as_deref(), Some("/g/e"));
    assert_eq!(fs::read(root.join("pga.db")).unwrap(), before);
    assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
}

#[test]
fn lutris_reads_while_lutris_holds_a_write_lock() {
    let root = TempDir::new().unwrap();
    database(root.path(), "('Busy','busy','wine','',1,NULL)");
    let writer = rusqlite::Connection::open(root.path().join("pga.db")).unwrap();
    writer.execute_batch("BEGIN EXCLUSIVE").unwrap();

    assert_eq!(names(&lutris::scan(&[root.path().into()])), ["Busy"]);
}

#[test]
fn lutris_missing_is_silent_and_corrupt_warns_once() {
    let (bad, good) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    assert_silent(lutris::scan(&[bad.path().join("nope")]));
    assert!(!bad.path().join("nope").exists());
    put(bad.path().join("pga.db"), &"not a database ".repeat(100));
    database(good.path(), "('Fine','fine','wine','',1,NULL)");

    let result = lutris::scan(&[bad.path().into(), good.path().into()]);

    assert_eq!(names(&result), ["Fine"]);
    assert_one_warning(&result, "Lutris");
}
