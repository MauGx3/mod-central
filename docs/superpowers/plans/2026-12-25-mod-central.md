# Mod Central Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:subagent-driven-development. The orchestrator commits; builders do not. Task 1 lands first, then 2 to 5 run in parallel on separate files.

**Goal:** A desktop app that lists installed games and links to their mods.
**Architecture:** Rust backend scans launchers, matches games against two lists and returns one `Library` value. React renders it. All links open through one validated backend command.
**Tech Stack:** Tauri 2.13, Rust 1.100, React 19, TypeScript, Vite 8, Vitest 5. Plain CSS, no UI library.
**Spec:** docs/superpowers/specs/2026-12-25-mod-central-design.md

## Global Constraints
- App name "Mod Central", identifier `io.github.maugx3.modcentral`, version 0.1.0.
- Never download, host or install mods. Only `https` URLs open. Webview gets no opener, shell, fs or http permission; strict CSP; nothing remote in the webview.
- The only network requests are GETs of the two list URLs, with `Application-Name: Mod Central` and `Application-Version` headers. Nothing about the user's games is sent.
- No `unwrap`/`expect` on external data. `cargo clippy --all-targets -- -D warnings` clean.
- UI text: sentence case, plain words.

## Review Focus
1. A corrupt or half-written launcher file: other games still show, plus one warning. (Task 2)
2. Names that nearly match ("Doom" and "Doom II", "Skyrim" and "Skyrim Special Edition"): no wrong confirmed link. (Task 3)
3. Captive portal returns HTML with status 200: the cached list survives. (Task 3)
4. Same game in Steam and Epic, or Epic and Heroic: separate stores both show; the same store and id shows once. (Task 3)
5. No games or no launchers: the UI explains and offers "Add game". (Task 4)

## Shared types (`src-tauri/src/model.rs`, mirrored in `src/types.ts`; serde camelCase, enums lowercase)
```rust
enum Store { Steam, Gog, Epic, Lutris, Manual }
struct InstalledGame { id: String /* "steam:377160" */, name: String, store: Store, store_id: Option<String>, install_dir: Option<String>, launcher: Option<String> /* "Heroic" */, has_workshop_data: bool }
struct ScanWarning { source: String, message: String }
struct ScanResult { games: Vec<InstalledGame>, warnings: Vec<ScanWarning> }
enum LinkKind { Standout, Site, Search }
struct ModLink { kind: LinkKind, site: String, title: String, description: Option<String>, url: String, mod_count: Option<u64> }
struct GameEntry { game: InstalledGame, links: Vec<ModLink> }   // JSON: { game, links }
struct ListStatus { nexus_updated_at: Option<u64>, catalogue_updated_at: Option<u64>, message: Option<String> } // unix seconds
struct Library { entries: Vec<GameEntry>, warnings: Vec<ScanWarning>, lists: ListStatus }
```
Commands (all return `Result<_, String>`): `get_library() -> Library` (scan, uses cached lists, no network), `refresh_lists(force: bool) -> Library`, `add_game(name: String) -> Library`, `remove_game(id: String) -> Library` (manual games only), `open_link(url: String) -> ()`.

Catalogue `catalogue/games.json`:
```json
{ "version": 1, "games": [ { "name": "Fallout 4", "aliases": [], "steamAppIds": ["377160"], "gogIds": [], "epicIds": [], "nexusDomain": "fallout4",
  "sites": [ { "site": "ModDB", "url": "https://www.moddb.com/games/fallout-4" } ],
  "standoutMods": [ { "name": "Fallout: London", "description": "...", "url": "https://..." } ] } ] }
```

### Task 1: Scaffold and CI
**Files:** package.json, vite/ts config, index.html, src/{main,App}.tsx, src/types.ts, src-tauri/** with all modules stubbed (`model`, `scan/{mod,steam,gog,epic,heroic,lutris}`, `catalogue`, `matching`, `lists`, `manual`, `commands`), icons, .gitignore, .github/workflows/{ci,release}.yml, `catalogue/games.json` with one entry.
- [ ] Shared types and command signatures above; stubs return empty values. All Rust dependencies for tasks 2 and 3 are already in Cargo.toml.
- [ ] CI on push to main and pull requests: Windows, Ubuntu, macOS; `npm ci`, `npm test`, `npm run build`, `cargo clippy`, `cargo test`, and a `tauri build` whose installers are uploaded as artifacts. Release on tag `v*`: draft release. Least-privilege `permissions`.
- [ ] Check: npm test, npm run build, cargo clippy, cargo test pass.

### Task 2: Scanners
**Files:** `src-tauri/src/scan/**`, `src-tauri/tests/fixtures/**`.
**Produces:** `scan::scan_all() -> ScanResult`. Each launcher has a function taking its root path(s) so tests run on any OS.
- [ ] Steam (all libraries; also Flatpak and Snap installs): skip tools (Proton, Steam Linux Runtime, Steamworks Common Redistributables, SteamVR); skip apps not fully installed; `has_workshop_data` from `steamapps/workshop/appworkshop_<id>.acf`.
- [ ] GOG: Windows registry `SOFTWARE\WOW6432Node\GOG.com\Games` (skip entries with `dependsOn` set); macOS `goggame-<id>.info` inside `/Applications/*.app`.
- [ ] Epic: `Data/Manifests/*.item` on Windows (ProgramData) and macOS; skip incomplete installs and entries that are not games or are DLC.
- [ ] Heroic (native and Flatpak): Epic (`legendaryConfig/legendary/installed.json`) and GOG (`gog_store/installed.json`, titles from the library cache). `store` is Epic or Gog, `launcher` "Heroic".
- [ ] Lutris (native and Flatpak): `pga.db` read-only, `installed = 1`; skip rows whose service is steam (Steam scan covers them).
- [ ] Tests per launcher: normal, missing (no warning), corrupt file (others survive, one warning), non-ASCII names.

### Task 3: Matching, lists and commands
**Files:** `src-tauri/src/{catalogue,matching,lists,manual,commands,lib}.rs`.
- [ ] `matching::normalise(&str) -> String`: lowercase, strip ™®©, fold accents, punctuation to spaces, collapse spaces. Edition words are removed only by `strip_edition` for: "game of the year edition", "goty edition", "goty", "definitive edition", "complete edition", "deluxe edition", "ultimate edition", "gold edition".
- [ ] Match order: catalogue by store id, then exact normalised name or alias. Nexus by catalogue `nexusDomain`, then exact normalised name, then edition-stripped name if exactly one Nexus game has it. Never fuzzy. Nexus names marking consoles (Switch, PlayStation, Xbox) never match by name.
- [ ] `matching::links_for(&InstalledGame, &Catalogue, &NexusIndex) -> Vec<ModLink>` implements the spec's order. Search URLs are percent-encoded.
- [ ] Dedupe by `(store, store_id)`; sort by name, case-insensitive.
- [ ] `lists`: fetch, validate by parsing (non-empty), write atomically, 24-hour freshness, size cap 20 MB, timeouts. A corrupt cache falls back to the built-in catalogue.
- [ ] `manual`: JSON in the app data dir, atomic writes; trimmed name, 1 to 200 characters, duplicates rejected; a corrupt file is kept aside, not overwritten.
- [ ] `open_link`: parse, `https` only, no credentials in the URL, then the opener plugin's Rust API. Work that blocks runs off the main thread.
- [ ] Tests for each line above, including Review Focus 2 to 4.

### Task 4: Interface
**Files:** `src/**`, index.html.
- [ ] Left: search, count, game list with store label. Right: game title, then sections Standout mods, Mod sites, Search elsewhere. Confirmed links and searches differ by label and icon, not only colour.
- [ ] Rescan, Refresh lists, Add game dialog, Remove (manual only), warnings, list age, load and error states, empty state.
- [ ] View menu in the current view: theme (system, day, night), density (comfortable, compact), show/hide and move sections. Kept in localStorage; bad stored values fall back to defaults.
- [ ] On start: `get_library`, then `refresh_lists(false)` in the background without losing the selection.
- [ ] Browser preview data when not inside Tauri, in dev builds only.
- [ ] Vitest tests for the above; WCAG AA contrast in both themes; usable at 720x480.

### Task 5: Catalogue and docs
**Files:** `catalogue/games.json`, `scripts/validate-catalogue.mjs` + test, `CONTRIBUTING.md`, `README.md`, issue template "Suggest a mod".
- [ ] About 20 widely modded games. Every URL checked against a live page or search result; anything unverified is left out.
- [ ] Validator (Node, no dependencies): schema, https only, unique ids and names, no direct file downloads (.zip, .7z, .rar, .exe). `npm run validate:catalogue`, run in CI.
