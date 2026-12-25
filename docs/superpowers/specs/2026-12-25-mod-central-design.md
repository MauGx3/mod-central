# Mod Central: design

**Status:** approved 2026-12-25 (public app).

## Intent
A desktop app for Windows, Linux and macOS that finds installed games and shows where to get mods for each: a standout project on its own site (Fallout: London) or the game's page on a mod site. It saves searching several sites per game.

## Non-goals and anti-goals
- Never host, mirror, download or install mods. The app opens links in the browser, nothing else.
- No account, no telemetry. The list of installed games never leaves the computer.
- A search link must never look like a confirmed page.

## Behaviour
- **Detection:** Steam, GOG, Epic; Heroic and Lutris. Games can be added and removed by hand. One broken launcher file must not stop the rest; the user sees a warning naming the launcher.
- **Links per game**, in this order:
  1. Standout mods, from the hand-picked catalogue.
  2. Mod sites. *Confirmed*: catalogue links, an exact Nexus Mods match (with mod count), Steam Workshop when the catalogue lists it or Steam has local workshop data for the game.
  3. Searches, labelled "Search ...": Nexus Mods and ModDB, each only when that site has no confirmed link. Steam games without confirmed Workshop get "Check Steam Workshop".
- **Vortex** is a manager for Nexus Mods, not a site: the Nexus link says "Works with Vortex".
- **Lists:** Nexus's public list `https://data.nexusmods.com/file/nexus-data/games.json` and this repo's `catalogue/games.json`. Fetched whole at most once per 24 hours or on Refresh, cached on disk; a failed or invalid download keeps the previous copy. The catalogue is also built in. The Nexus list is not redistributed.
- **Look:** list and detail panes; day, night and system themes; density independent of theme; sections can be hidden and reordered; keyboard usable.

## Approaches considered
- **Tauri 2 (picked):** small installers, Rust suits file, registry and SQLite reading.
- Electron: simplest tooling, but ships a browser of about 100 MB.
- Qt: native feel, but slower UI work and heavier packaging.

## Limits
ModDB has no public lookup we found, so its links are hand-checked or searches. Builds are unsigned until certificates exist. The remote catalogue works only once the repo is public; until then the built-in copy is used.
