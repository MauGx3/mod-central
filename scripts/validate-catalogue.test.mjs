import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { validate } from "./validate-catalogue.mjs";

const game = (changes = {}) => ({
  name: "Example",
  aliases: [],
  steamAppIds: ["10"],
  gogIds: [],
  epicIds: [],
  nexusDomain: "example",
  sites: [{ site: "ModDB", url: "https://www.moddb.com/games/example" }],
  standoutMods: [{ name: "Mod", description: "A mod.", url: "https://example.org/mod" }],
  ...changes,
});
const check = (...games) => validate({ version: 1, games }).join("\n");
const urlAt = (url) => game({ standoutMods: [{ name: "Mod", description: "A mod.", url }] });
const site = (name, url) => game({ sites: [{ site: name, url }] });
const other = (changes) =>
  game({ name: "Other", steamAppIds: ["11"], nexusDomain: "other", ...changes });

test("accepts a valid catalogue", () => {
  assert.equal(check(game(), other()), "");
});

test("accepts the real catalogue, with Fallout: London under Fallout 4", () => {
  const catalogue = JSON.parse(readFileSync(new URL("../catalogue/games.json", import.meta.url), "utf8"));
  assert.deepEqual(validate(catalogue), []);
  const fallout4 = catalogue.games.find((entry) => entry.steamAppIds.includes("377160"));
  assert.ok(fallout4.standoutMods.some((mod) => mod.name === "Fallout: London"));
});

test("rejects a wrong shape", () => {
  assert.match(validate([]).join(), /must be an object/);
  assert.match(validate({ version: 2, games: [] }).join(), /version[\s\S]*non-empty/);
  assert.match(check(game({ aliases: "x" })), /aliases/);
  assert.match(check(game({ steamAppIds: [10] })), /steamAppIds/);
  assert.match(check(game({ extra: true })), /unknown field "extra"/);
  assert.match(check(game({ standoutMods: [{ name: "Mod", url: "https://example.org" }] })), /description/);
  assert.match(check(game({ sites: undefined })), /sites: must be a list/);
});

test("allows only https URLs without credentials", () => {
  assert.match(check(urlAt("http://example.org/")), /https/);
  assert.match(check(urlAt("javascript:alert(1)")), /https/);
  assert.match(check(urlAt("not a url")), /not a valid URL/);
  assert.match(check(urlAt("https://user:pass@example.org/")), /credentials/);
});

test("rejects direct file downloads", () => {
  for (const url of [
    "https://example.org/a.zip",
    "https://example.org/a.7z?x=1",
    "https://example.org/a.RAR",
    "https://example.org/setup.exe/",
    "https://example.org/get?file=a.zip",
  ]) {
    assert.match(check(urlAt(url)), /direct file download/, url);
  }
});

test("allows a shared name only when every entry sharing it has a store id", () => {
  assert.equal(check(game(), other({ name: "Example" })), "");
  assert.equal(check(game(), other({ name: "Example", steamAppIds: [], gogIds: ["5"] })), "");
  const bare = other({ name: "Example", steamAppIds: [] });
  assert.match(check(game(), bare), /name "Example" is used twice/);
  assert.match(check(bare, game()), /name "Example" is used twice/);
  const third = other({ name: "Example", steamAppIds: ["12"], nexusDomain: "third" });
  assert.match(check(game(), bare, third), /used twice/);
  assert.match(check(game({ aliases: ["example"] })), /used twice/);
});

test("rejects repeated ids and Nexus domains", () => {
  assert.match(check(game(), other({ steamAppIds: ["10"] })), /id 10 is used twice/);
  assert.match(check(game(), other({ nexusDomain: "example" })), /"example" is used twice/);
});

test("keeps Nexus Mods out of sites", () => {
  assert.match(check(site("ModDB", "https://www.nexusmods.com/example")), /nexusDomain/);
});

test("accepts each allowed site on its own host", () => {
  for (const [name, url] of [
    ["ModDB", "https://www.moddb.com/games/x"],
    ["Steam Workshop", "https://steamcommunity.com/app/10/workshop/"],
    ["Modrinth", "https://modrinth.com/discover/mods"],
    ["CurseForge", "https://www.curseforge.com/minecraft"],
    ["Thunderstore", "https://thunderstore.io/c/valheim/"],
    ["mod.io", "https://mod.io/g/x"],
  ]) {
    assert.equal(check(site(name, url)), "", name);
  }
});

test("rejects mislabelled and unknown sites", () => {
  for (const name of ["ModDB", "Steam Workshop", "Modrinth", "CurseForge", "Thunderstore", "mod.io"]) {
    assert.match(check(site(name, "https://evil.example/w")), /links must be on/, name);
  }
  assert.match(check(site("Other", "https://example.org/")), /unknown site/);
  assert.match(check(site("Nexus Mods", "https://example.org/")), /use nexusDomain/);
});

test("requires the Workshop URL of one of the game's Steam ids", () => {
  for (const path of ["app/11/workshop/", "app/10/", "app/10/workshop/x", "app/10/workshop/?a=1", "w"]) {
    assert.match(check(site("Steam Workshop", `https://steamcommunity.com/${path}`)), /Workshop URL/, path);
  }
});

test("rejects disguised and further kinds of download", () => {
  const paths = ["a.zip/download", "a%2Ezip", "a%252Ezip", "a.zip%20", "a.zip.", "x%2Fa.zip", "get?file=a.zip",
    "get?file=a%2Ezip&x=1", "get?a.zip", "get?file=dir/a.zip/download"];
  const types = ["tgz", "tar.gz", "tar.zst", "msix", "msi", "bat", "cmd", "ps1", "rpm", "deb", "dmg", "pkg",
    "appimage", "jar", "iso", "sh"];
  for (const path of [...paths, ...types.map((type) => `a.${type}`)]) {
    assert.match(check(urlAt(`https://example.org/${path}`)), /direct file download/, path);
  }
});

test("accepts ordinary pages", () => {
  for (const url of [
    "https://example.org/downloads",
    "https://example.org/downloads/zip",
    "https://example.sh/mods/",
    "https://example.zip/page?tab=files",
  ]) {
    assert.equal(check(urlAt(url)), "", url);
  }
});

test("rejects hidden characters in any text", () => {
  for (const character of ["\u0000", "\n", "\u007f", "\u202e", "\u2066", "\u200b", "\u200d", "\ufeff", "\u00ad"]) {
    const bad = `a${character}b`;
    for (const entry of [
      game({ name: bad }),
      game({ aliases: [bad] }),
      game({ standoutMods: [{ name: "Mod", description: bad, url: "https://example.org/" }] }),
      urlAt(`https://example.org/${bad}`),
    ]) {
      assert.match(check(entry), /invisible character/, JSON.stringify(bad));
    }
  }
});

test("rejects whitespace, local or disguised hosts, ports and credentials in URLs", () => {
  const cases = {
    whitespace: ["https://example.org/a b", "https://example.org/a\u00a0b", "https://exam\tple.org/"],
    "public domain name": [
      "https://localhost/",
      "https://localhost./",
      "https://a.localhost/",
      "https://127.0.0.1/",
      "https://127.1/",
      "https://2130706433/",
      "https://[::1]/",
      "https://intranet/",
      "https://xn--mddb-5qa.com/",
      "https://m\u00f6ddb.com/",
    ],
    port: ["https://example.org:443/", "https://example.org:8443/", "https://example.org:/"],
    credentials: ["https://user@example.org/", "https://@example.org/"],
  };
  for (const [message, urls] of Object.entries(cases)) {
    for (const url of urls) assert.match(check(urlAt(url)), new RegExp(message), url);
  }
});

test("accepts the characters Nexus domain names use, and no URL-unsafe ones", () => {
  for (const domain of ["fableIII", "steins;gateelite", "outcast1.1", "terra-memoria", "NO-SKIN", "baldi'sbasics"]) {
    assert.equal(check(game({ nexusDomain: domain })), "", domain);
  }
  for (const domain of ["", ".", "..", "a/b", "a b", "a?b", "a#b", "a%2F", "a\\b", "a&b"]) {
    assert.match(check(game({ nexusDomain: domain })), /nexusDomain/, domain);
  }
});

test("rejects downloads next to an invalid escape, more file types and archive parts", () => {
  const paths = ["a%FF%2Ezip", "%FF/a%2Ezip", "a%2Ezip%FF", "a.zip%C2%A0", "a%FF%252Ezip", "a.apk", "a.run",
    "a.scr", "a.vpk", "a.mrpack", "a.7z.001", "a.zip.002", "a.r00", "a.z01", "a.part1.rar"];
  for (const path of paths) {
    assert.match(check(urlAt(`https://e.org/${path}`)), /direct file download/, path);
  }
});

test("rejects empty host labels and reserved suffixes", () => {
  const hosts = ["a..org", ".example.org", "example.org.", "a.local", "a.internal", "a.lan", "a.test",
    "a.home.arpa", "a.localhost", "a.invalid", "a.example", "a.local."];
  for (const host of hosts) {
    assert.match(check(urlAt(`https://${host}/`)), /public domain name/, host);
  }
  assert.equal(check(urlAt("https://test.org/")), "");
});
