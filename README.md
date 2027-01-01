# Mod Central

A desktop app for Windows, Linux and macOS. It lists the games installed on your computer and shows where to find mods for each one: a project's own site (for example Fallout: London), or the game's page on a mod site such as Nexus Mods, ModDB or Steam Workshop.

## What it never does

- It never hosts, mirrors, downloads or installs mods. It opens links in your browser.
- It has no accounts and no telemetry. Your list of games never leaves your computer.
- It never presents a search link as a confirmed mod page.

The only network requests it makes are to fetch two public lists: the Nexus Mods game list and this repository's catalogue (`catalogue/games.json`). A copy of the catalogue is built into the app.

## Supported launchers

| Launcher | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Steam | Yes | Yes | Yes (including Flatpak and Snap) |
| GOG | Yes | Yes | Through Heroic or Lutris |
| Epic Games | Yes | Yes | Through Heroic or Lutris |
| Heroic | Yes | Yes | Yes (including Flatpak) |
| Lutris | No | No | Yes (including Flatpak) |

You can also add and remove games by hand.

## Builds

Builds are unsigned for now (the macOS build has only an ad-hoc signature). Windows may warn you before running the app. On macOS you must allow it in System Settings, under Privacy & Security.

## Development

You need:

- Node.js 22 (22.22.2 or later)
- Rust (stable), from [rustup](https://rustup.rs/)
- On Linux, the Tauri system packages. On Debian or Ubuntu:

```sh
sudo apt-get update
sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf xdg-utils
```

Other systems are covered in the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

Install and run:

```sh
npm ci
npm run tauri dev
```

Tests and checks:

```sh
npm test
npm run build
npm run validate:catalogue
node --test scripts/validate-catalogue.test.mjs
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Suggesting a mod

Open an issue with the "Suggest a mod" template, or edit `catalogue/games.json` and open a pull request. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

[MIT](LICENSE).

## Affiliation

Mod Central is not affiliated with or endorsed by Nexus Mods, ModDB, Modrinth, CurseForge, Valve, Steam, GOG, Epic Games, Heroic, Lutris, or any game publisher or mod team. Names and trademarks belong to their owners.
