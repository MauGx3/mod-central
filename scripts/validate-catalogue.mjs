// Checks catalogue/games.json. No dependencies.
import { readFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";

const GAME_KEYS = ["name", "aliases", "steamAppIds", "gogIds", "epicIds", "nexusDomain", "sites", "standoutMods"];
const ID_KEYS = ["steamAppIds", "gogIds", "epicIds"];
const DOWNLOAD =
  /\.(zip|7z|rar|gz|bz2|xz|zst|tgz|tbz2|txz|tar(\.[a-z0-9]+)?|exe|msix|msi|bat|cmd|ps1|sh|rpm|deb|dmg|pkg|appimage|jar|iso|apk|run|scr|vpk|mrpack|[rz]\d{2,3}|(zip|7z|rar)\.\d+)$/i;
// Domain suffixes that are reserved or only resolve on a local network.
const RESERVED = /(^|\.)(local|internal|lan|test|home\.arpa|localhost|invalid|example)$/;
// Control, format (bidi, zero-width) and other invisible characters.
const HIDDEN = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}\p{Default_Ignorable_Code_Point}]/u;
// The characters that appear in Nexus Mods domain names, all safe in a URL path.
const NEXUS_DOMAIN = /^[A-Za-z0-9][A-Za-z0-9._;'-]*$/;

/** Site names allowed in `sites`, each with the hosts it may link to. */
const SITES = new Map([
  ["ModDB", ["www.moddb.com", "moddb.com"]],
  ["Steam Workshop", ["steamcommunity.com"]],
  ["Modrinth", ["modrinth.com"]],
  ["CurseForge", ["www.curseforge.com", "curseforge.com"]],
  ["Thunderstore", ["thunderstore.io"]],
  ["mod.io", ["mod.io"]],
]);

const isObject = (value) => typeof value === "object" && value !== null && !Array.isArray(value);
const isText = (value) => typeof value === "string" && value.trim() === value && value !== "";

function decode(text) {
  // One ASCII escape at a time, so that an invalid byte next to it cannot stop the decoding.
  // Repeats so that double encoding such as %252E is also seen.
  let current = text;
  for (;;) {
    const next = current.replace(/%([0-7][0-9a-f])/gi, (_, hex) => String.fromCharCode(parseInt(hex, 16)));
    if (next === current) return current;
    current = next;
  }
}

function isDownload(url) {
  const parts = [url.pathname, ...[...url.searchParams].flat()];
  return parts
    .flatMap((part) => decode(part).split(/[/\\?#&=;]/))
    .some((segment) => DOWNLOAD.test(segment.replace(/(%[89a-f][0-9a-f]|[\s.\0])+$/iu, "")));
}

/** Returns the parsed URL, or undefined if it cannot be parsed. */
function checkUrl(value, where, errors) {
  let url;
  try {
    url = new URL(value);
  } catch {
    errors.push(`${where}: not a valid URL`);
    return undefined;
  }
  if (/\s/u.test(value)) errors.push(`${where}: URL must not contain whitespace`);
  if (url.protocol !== "https:" || !/^https:\/\/[^/\\]/i.test(value)) {
    errors.push(`${where}: URL must use https`);
    return url;
  }
  // Read from the raw text: the parser drops an empty "@" and the default port.
  const authority = value.slice("https://".length).split(/[/\\?#]/)[0];
  if (authority.includes("@")) errors.push(`${where}: URL must not contain credentials`);
  if (/:\d*$/.test(authority)) errors.push(`${where}: URL must not have a port`);
  const host = url.hostname;
  const labels = host.split(".");
  if (
    host.startsWith("[") ||
    /^[\d.]+$/.test(host) ||
    labels.length < 2 ||
    labels.includes("") ||
    RESERVED.test(host.replace(/\.+$/, "")) ||
    labels.some((label) => label.startsWith("xn--"))
  ) {
    errors.push(`${where}: URL host must be a public domain name`);
  }
  if (isDownload(url)) errors.push(`${where}: URL must not be a direct file download`);
  return url;
}

function checkSite(item, game, where, errors) {
  if (!isObject(item) || !isText(item.site) || !isText(item.url)) return; // reported by checkList
  const url = URL.canParse(item.url) ? new URL(item.url) : undefined;
  if (item.site === "Nexus Mods" || /(^|\.)nexusmods\.com\.?$/.test(url?.hostname)) {
    errors.push(`${where}: use nexusDomain for Nexus Mods`);
    return;
  }
  const hosts = SITES.get(item.site);
  if (!hosts) {
    errors.push(`${where}: unknown site "${item.site}"`);
    return;
  }
  if (!url) return;
  if (!hosts.includes(url.hostname)) {
    errors.push(`${where}: ${item.site} links must be on ${hosts.join(" or ")}`);
  }
  if (item.site === "Steam Workshop") {
    const id = /^\/app\/(\d+)\/workshop\/$/.exec(url.pathname)?.[1];
    if (!id || url.search || url.hash || !game.steamAppIds?.includes?.(id)) {
      errors.push(`${where}: Workshop URL must be /app/<id>/workshop/ with one of this game's steamAppIds`);
    }
  }
}

/** Looks at every string in the catalogue, including field names. */
function checkHidden(value, where, errors) {
  if (typeof value === "string") {
    if (HIDDEN.test(value)) errors.push(`${where}: contains a control or invisible character`);
  } else if (typeof value === "object" && value !== null) {
    for (const [key, child] of Object.entries(value)) {
      checkHidden(key, where, errors);
      checkHidden(child, `${where}.${key}`, errors);
    }
  }
}

function checkKeys(object, allowed, where, errors) {
  for (const key of Object.keys(object)) {
    if (!allowed.includes(key)) errors.push(`${where}: unknown field "${key}"`);
  }
}

function checkList(list, keys, where, errors) {
  if (!Array.isArray(list)) {
    errors.push(`${where}: must be a list`);
    return;
  }
  const seen = new Set();
  list.forEach((item, index) => {
    const at = `${where}[${index}]`;
    if (!isObject(item)) {
      errors.push(`${at}: must be an object`);
      return;
    }
    checkKeys(item, keys, at, errors);
    for (const key of keys) {
      if (!isText(item[key])) errors.push(`${at}.${key}: must be non-empty text`);
    }
    if (isText(item.url)) {
      checkUrl(item.url, `${at}.url`, errors);
      if (seen.has(item.url)) errors.push(`${at}.url: listed twice`);
      seen.add(item.url);
    }
  });
}

/** Returns a list of problems. An empty list means the catalogue is valid. */
export function validate(catalogue) {
  if (!isObject(catalogue)) return ["catalogue: must be an object"];
  const errors = [];
  checkHidden(catalogue, "catalogue", errors);
  checkKeys(catalogue, ["version", "games"], "catalogue", errors);
  if (catalogue.version !== 1) errors.push("version: must be 1");
  if (!Array.isArray(catalogue.games) || catalogue.games.length === 0) {
    errors.push("games: must be a non-empty list");
    return errors;
  }

  // For each name, whether every entry using it so far has a store id to tell it apart.
  const names = new Map();
  const ids = new Set();
  const domains = new Set();
  const claim = (set, key, message) => {
    if (set.has(key)) errors.push(message);
    set.add(key);
  };

  catalogue.games.forEach((game, index) => {
    if (!isObject(game)) {
      errors.push(`games[${index}]: must be an object`);
      return;
    }
    const where = isText(game.name) ? game.name : `games[${index}]`;
    checkKeys(game, GAME_KEYS, where, errors);

    if (!isText(game.name)) errors.push(`${where}: name must be non-empty text`);
    if (!Array.isArray(game.aliases) || !game.aliases.every(isText)) {
      errors.push(`${where}.aliases: must be a list of non-empty text`);
    }
    const hasStoreId = ID_KEYS.some((key) => Array.isArray(game[key]) && game[key].length > 0);
    const own = new Set();
    for (const name of [game.name, ...(Array.isArray(game.aliases) ? game.aliases : [])]) {
      if (!isText(name)) continue;
      const key = name.toLowerCase();
      if (own.has(key) || (names.has(key) && !(hasStoreId && names.get(key)))) {
        errors.push(`${where}: name "${name}" is used twice`);
      }
      own.add(key);
      names.set(key, hasStoreId && (names.get(key) ?? true));
    }

    for (const key of ID_KEYS) {
      const list = game[key];
      const pattern = key === "steamAppIds" ? /^[1-9]\d*$/ : /^[\w-]+$/;
      if (!Array.isArray(list) || !list.every((id) => typeof id === "string" && pattern.test(id))) {
        errors.push(`${where}.${key}: must be a list of ids written as text`);
        continue;
      }
      for (const id of list) claim(ids, `${key}:${id}`, `${where}.${key}: id ${id} is used twice`);
    }

    if (game.nexusDomain !== undefined) {
      if (typeof game.nexusDomain !== "string" || !NEXUS_DOMAIN.test(game.nexusDomain)) {
        errors.push(`${where}.nexusDomain: must be a Nexus Mods domain_name`);
      } else {
        claim(domains, game.nexusDomain.toLowerCase(), `${where}.nexusDomain: "${game.nexusDomain}" is used twice`);
      }
    }

    checkList(game.sites, ["site", "url"], `${where}.sites`, errors);
    checkList(game.standoutMods, ["name", "description", "url"], `${where}.standoutMods`, errors);
    if (Array.isArray(game.sites)) {
      game.sites.forEach((item, at) => checkSite(item, game, `${where}.sites[${at}]`, errors));
    }
  });
  return errors;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const path = process.argv[2] ?? fileURLToPath(new URL("../catalogue/games.json", import.meta.url));
  let errors;
  let catalogue;
  try {
    catalogue = JSON.parse(readFileSync(path, "utf8"));
    errors = validate(catalogue);
  } catch (error) {
    errors = [error.message];
  }
  if (errors.length > 0) {
    console.error(errors.join("\n"));
    process.exitCode = 1;
  } else {
    console.log(`Catalogue is valid: ${catalogue.games.length} games.`);
  }
}
