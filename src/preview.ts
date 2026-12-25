// Sample data for `npm run dev` in a browser. Never part of a release build.
// Try ?preview=empty, ?preview=error or ?preview=many.
import type { GameEntry, Library, ModLink, Store } from "./types";

const mode = new URLSearchParams(location.search).get("preview");

function link(kind: ModLink["kind"], site: string, title: string, url: string, more: Partial<ModLink> = {}): ModLink {
  return { kind, site, title, url, description: null, modCount: null, ...more };
}

function search(name: string): ModLink[] {
  const q = encodeURIComponent(name);
  return [
    link("search", "Nexus Mods", "Search Nexus Mods", `https://www.nexusmods.com/search?q=${q}`),
    link("search", "ModDB", "Search ModDB", `https://www.moddb.com/search?q=${q}`),
    link("search", "Steam Workshop", "Check Steam Workshop", `https://steamcommunity.com/workshop/browse?q=${q}`),
  ];
}

function entry(name: string, store: Store, links: ModLink[], launcher: string | null = null): GameEntry {
  const id = `${store}:${name}`;
  return { game: { id, name, store, storeId: name, installDir: null, launcher, hasWorkshopData: false }, links };
}

const nexus = (domain: string, modCount: number) =>
  link("site", "Nexus Mods", "Nexus Mods", `https://www.nexusmods.com/${domain}`, {
    modCount,
    description: "Works with Vortex",
  });

let entries: GameEntry[] = [
  entry("Baldur's Gate 3", "gog", [nexus("baldursgate3", 14210), ...search("Baldur's Gate 3").slice(1, 2)]),
  entry("Cyberpunk 2077", "epic", [nexus("cyberpunk2077", 18432)], "Heroic"),
  entry("Fallout 4", "steam", [
    link("standout", "Fallout: London", "Fallout: London", "https://fallout4london.com/", {
      description: "A free total conversion by Team FOLON, set in post-nuclear London.",
    }),
    nexus("fallout4", 79383),
    link("site", "ModDB", "ModDB", "https://www.moddb.com/games/fallout-4"),
    link("search", "Steam Workshop", "Check Steam Workshop", "https://steamcommunity.com/app/377160/workshop/"),
  ]),
  entry("Half-Life 2", "steam", [link("site", "ModDB", "ModDB", "https://www.moddb.com/games/half-life-2")]),
  entry("Obscure Indie Game", "lutris", search("Obscure Indie Game")),
  entry(
    "The Extraordinarily Long Winded Adventures of a Cartographer Who Would Not Stop Naming Things: " +
      "Anniversary Collector's Remastered Edition With All Expansions and Soundtrack Included Forever and Ever More",
    "manual",
    search("Cartographer"),
  ),
  entry("The Witcher 3: Wild Hunt", "gog", [nexus("witcher3", 7650)]),
];

if (mode === "empty") entries = [];
if (mode === "many") {
  entries = Array.from({ length: 1000 }, (_, i) => {
    const name = `Sample game ${String(i + 1).padStart(4, "0")}`;
    return entry(name, "steam", search(name));
  });
}

const library = (): Library => ({
  entries: [...entries],
  warnings: mode === "empty" ? [{ source: "Heroic", message: "installed.json could not be read" }] : [],
  lists: { nexusUpdatedAt: Math.floor(Date.now() / 1000) - 7200, catalogueUpdatedAt: null, message: null },
});

export async function preview(command: string, args: Record<string, unknown> = {}): Promise<unknown> {
  if (mode === "error" && command !== "open_link") throw "Could not read the game library (sample error)";
  if (command === "open_link") return void window.open(args.url as string, "_blank", "noopener");
  if (command === "add_game") entries = [...entries, entry(args.name as string, "manual", search(args.name as string))];
  if (command === "remove_game") entries = entries.filter((e) => e.game.id !== args.id);
  entries.sort((a, b) => a.game.name.localeCompare(b.game.name));
  return library();
}
