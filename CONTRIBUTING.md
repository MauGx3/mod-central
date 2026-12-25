# Contributing

Contributions are under the [MIT licence](LICENSE).

## Suggest a mod or a game

Open an issue with the "Suggest a mod" template, or edit `catalogue/games.json` yourself and open a pull request.

## Catalogue rules

- Link to the project's own site or its official mod page, never to a file.
- Only legitimate projects. Nothing pirated, and nothing that redistributes game files without permission.
- Check every link and id against a live page. Leave out what you cannot check.
- Describe a mod in one plain, factual sentence in your own words. If it is not released, say so.
- Take `nexusDomain` from the `domain_name` field of the [Nexus Mods game list](https://data.nexusmods.com/file/nexus-data/games.json). Do not add Nexus Mods to `sites`.
- Add Steam Workshop to `sites` only if the game has one.

## Allowed sites

`sites` accepts only these names and hosts. Nexus Mods goes in `nexusDomain`.

| Site | Hosts |
| --- | --- |
| ModDB | `www.moddb.com`, `moddb.com` |
| Steam Workshop | `steamcommunity.com`, as `/app/<id>/workshop/` with an id from the entry's `steamAppIds` |
| Modrinth | `modrinth.com` |
| CurseForge | `www.curseforge.com`, `curseforge.com` |
| Thunderstore | `thunderstore.io` |
| mod.io | `mod.io` |

To add a site, add its name and hosts to `SITES` in `scripts/validate-catalogue.mjs`, add it to this table and to the test of allowed sites, and explain in the pull request why it is a legitimate mod site.

## Entry format

```json
{
  "name": "Fallout 4",
  "aliases": [],
  "steamAppIds": ["377160"],
  "gogIds": [],
  "epicIds": [],
  "nexusDomain": "fallout4",
  "sites": [{ "site": "ModDB", "url": "https://www.moddb.com/games/fallout-4" }],
  "standoutMods": [
    {
      "name": "Fallout: London",
      "description": "A free total conversion by Team FOLON, set in post-nuclear London.",
      "url": "https://fallout4london.com/"
    }
  ]
}
```

Editions with their own Steam app id and mods, such as Skyrim and Skyrim Special Edition, are separate entries.

Store ids must be unique. Two entries may share a name or alias, such as a game and its remake, only if every entry sharing it has at least one store id.

## Check your change

```sh
node scripts/validate-catalogue.mjs
node --test scripts/validate-catalogue.test.mjs
```

## Releasing

1. Set the new version in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` and `src-tauri/tauri.conf.json`, then merge.
2. Push a tag on the merged commit: `v0.1.0-beta.N` for a beta, or `v0.1.0` for a full release. The tag must match the version.
3. When the Release workflow finishes, check the draft release and publish it.
