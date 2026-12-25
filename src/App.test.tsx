import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, expect, test, vi } from "vitest";
import App from "./App";
import { DEFAULT_PREFS, loadPrefs, PREFS_KEY } from "./prefs";
import type { GameEntry, Library, ModLink } from "./types";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (command: string, args?: unknown) => invoke(command, args),
  isTauri: () => true,
}));

const link = (kind: ModLink["kind"], title: string, url: string, extra: Partial<ModLink> = {}): ModLink => ({
  kind,
  title,
  url,
  site: title,
  description: null,
  modCount: null,
  ...extra,
});

const entry = (name: string, links: ModLink[] = [], store: GameEntry["game"]["store"] = "steam"): GameEntry => ({
  game: {
    id: `${store}:${name}`,
    name,
    store,
    storeId: name,
    installDir: null,
    launcher: null,
    hasWorkshopData: false,
  },
  links,
});

const fallout = entry("Fallout 4", [
  link("standout", "Fallout: London", "https://fallout4london.com/"),
  link("site", "Nexus Mods", "https://www.nexusmods.com/fallout4", { modCount: 79383, description: "Works with Vortex" }),
  link("search", "Search ModDB", "https://www.moddb.com/search?q=Fallout%204"),
]);
const obscure = entry("Obscure Game", [link("search", "Search Nexus Mods", "https://www.nexusmods.com/search?q=o")], "gog");
const mine = entry("Zed", [], "manual");

const library = (entries: GameEntry[], extra: Partial<Library> = {}): Library => ({
  entries,
  warnings: [],
  lists: { nexusUpdatedAt: null, catalogueUpdatedAt: null, message: null },
  ...extra,
});

type Handler = (args: Record<string, unknown>) => unknown;
let handlers: Record<string, Handler>;

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((r) => (resolve = r));
  return { promise, resolve };
}

beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function () {
    this.setAttribute("open", "");
  };
  HTMLDialogElement.prototype.close = function () {
    this.removeAttribute("open");
    this.dispatchEvent(new Event("close"));
  };
});

beforeEach(() => {
  localStorage.clear();
  const base = library([fallout, obscure, mine]);
  handlers = {
    get_library: () => base,
    refresh_lists: () => base,
    add_game: ({ name }) => library([...base.entries, entry(name as string, [], "manual")]),
    remove_game: ({ id }) => library(base.entries.filter((e) => e.game.id !== id)),
    open_link: () => undefined,
  };
  invoke.mockReset();
  invoke.mockImplementation(async (command: string, args: Record<string, unknown> = {}) => handlers[command](args));
});

afterEach(cleanup);

const options = () => screen.getAllByRole("option");
const selected = () => options().find((o) => o.getAttribute("aria-selected") === "true")!;
const title = () => screen.getByRole("heading", { level: 2 }).textContent;
async function start() {
  const view = render(<App />);
  await screen.findAllByRole("option");
  return view;
}

test("lists games, then refreshes lists in the background without forcing", async () => {
  await start();
  expect(screen.getByRole("heading", { level: 1, name: "Mod Central" })).toBeTruthy();
  expect(options()).toHaveLength(3);
  expect(invoke).toHaveBeenCalledWith("refresh_lists", { force: false });
  expect(title()).toBe("Fallout 4");
});

test("shows confirmed links and searches differently, with host and mod count", async () => {
  await start();
  expect(screen.getByText(`${new Intl.NumberFormat().format(79383)} mods`)).toBeTruthy();
  expect(screen.getByText("fallout4london.com")).toBeTruthy();
  const open = screen.getByRole("button", { name: "Open page: Fallout: London on fallout4london.com" });
  const search = screen.getByRole("button", { name: "Search ModDB on www.moddb.com" });
  expect(open.textContent).toBe("Open page");
  expect(search.textContent).toBe("Search");
  expect(open.querySelector("svg")!.innerHTML).not.toBe(search.querySelector("svg")!.innerHTML);
  fireEvent.click(open);
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("open_link", { url: "https://fallout4london.com/" }));
});

test("reports a link that would not open", async () => {
  handlers.open_link = () => Promise.reject("No browser found");
  await start();
  fireEvent.click(screen.getByRole("button", { name: /^Open page: Fallout: London/ }));
  expect((await screen.findByRole("alert")).textContent).toContain("No browser found");
});

test("says when a game has only searches", async () => {
  await start();
  fireEvent.click(screen.getByRole("option", { name: /Obscure Game/ }));
  expect(screen.getByText("No confirmed mod pages yet")).toBeTruthy();
});

test("moves through games with arrow keys using one tab stop", async () => {
  await start();
  selected().focus();
  fireEvent.keyDown(selected(), { key: "ArrowDown" });
  expect(title()).toBe("Obscure Game");
  expect(document.activeElement).toBe(selected());
  expect(options().filter((o) => o.tabIndex === 0)).toEqual([selected()]);
  fireEvent.keyDown(selected(), { key: "End" });
  expect(title()).toBe("Zed");
  fireEvent.keyDown(selected(), { key: "Home" });
  expect(title()).toBe("Fallout 4");
});

test("searches by name and handles no results", async () => {
  await start();
  fireEvent.change(screen.getByRole("searchbox"), { target: { value: "obsc" } });
  await waitFor(() => expect(options()).toHaveLength(1));
  expect(screen.getByText("1 of 3 games")).toBeTruthy();
  fireEvent.change(screen.getByRole("searchbox"), { target: { value: "qqqq" } });
  await waitFor(() => expect(screen.queryAllByRole("option")).toHaveLength(0));
  fireEvent.click(screen.getByRole("button", { name: "Clear search" }));
  await waitFor(() => expect(options()).toHaveLength(3));
});

test("copes with 1,000 games and 200 character names", async () => {
  const long = "x".repeat(200);
  const many = library([entry(long), ...Array.from({ length: 999 }, (_, i) => entry(`Game ${i}`))]);
  handlers.get_library = handlers.refresh_lists = () => many;
  await start();
  expect(options()).toHaveLength(1000);
  expect(title()).toBe(long);
});

test("adds a game in a dialog, selects it and returns focus", async () => {
  await start();
  const trigger = screen.getByRole("button", { name: "Add game" });
  trigger.focus();
  fireEvent.click(trigger);
  const dialog = screen.getByRole("dialog");
  fireEvent.change(within(dialog).getByRole("textbox"), { target: { value: "  Doom  " } });
  fireEvent.click(within(dialog).getByRole("button", { name: "Add game" }));
  await waitFor(() => expect(title()).toBe("Doom"));
  expect(invoke).toHaveBeenCalledWith("add_game", { name: "Doom" });
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(document.activeElement).toBe(trigger);
});

test("keeps the dialog open with the reason when adding fails", async () => {
  handlers.add_game = () => Promise.reject("That game is already in the list");
  await start();
  fireEvent.click(screen.getByRole("button", { name: "Add game" }));
  const dialog = screen.getByRole("dialog");
  fireEvent.change(within(dialog).getByRole("textbox"), { target: { value: "Zed" } });
  fireEvent.click(within(dialog).getByRole("button", { name: "Add game" }));
  expect((await within(dialog).findByRole("alert")).textContent).toContain("already in the list");
  fireEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("offers Remove for manual games only", async () => {
  await start();
  expect(screen.queryByRole("button", { name: /^Remove/ })).toBeNull();
  fireEvent.click(screen.getByRole("option", { name: /Zed/ }));
  fireEvent.click(screen.getByRole("button", { name: "Remove game" }));
  await waitFor(() => expect(options()).toHaveLength(2));
  expect(invoke).toHaveBeenCalledWith("remove_game", { id: "manual:Zed" });
  expect(title()).toBe("Obscure Game");
});

test("a late refresh does not undo an added game", async () => {
  const slow = deferred<Library>();
  const after = library([fallout, entry("Doom", [], "manual")]);
  handlers.refresh_lists = () => slow.promise;
  handlers.add_game = () => after;
  await start();
  handlers.get_library = () => after;
  fireEvent.click(screen.getByRole("button", { name: "Add game" }));
  fireEvent.change(within(screen.getByRole("dialog")).getByRole("textbox"), { target: { value: "Doom" } });
  fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Add game" }));
  await waitFor(() => expect(title()).toBe("Doom"));
  await act(async () => slow.resolve(library([fallout])));
  expect(options()).toHaveLength(2);
  expect(title()).toBe("Doom");
});

test("a refresh that lands while a removal is pending waits for it", async () => {
  const refresh = deferred<Library>();
  const removal = deferred<Library>();
  const after = library([fallout, obscure]);
  handlers.refresh_lists = () => refresh.promise;
  handlers.remove_game = () => removal.promise;
  await start();
  fireEvent.click(screen.getByRole("option", { name: /Zed/ }));
  fireEvent.click(screen.getByRole("button", { name: "Remove game" }));
  await act(async () => refresh.resolve(library([fallout, obscure, mine])));
  handlers.get_library = () => after;
  await act(async () => removal.resolve(after));
  await waitFor(() => expect(options()).toHaveLength(2));
});

test("keeps the selection across a refresh and announces the result", async () => {
  const slow = deferred<Library>();
  handlers.refresh_lists = () => slow.promise;
  await start();
  fireEvent.click(screen.getByRole("option", { name: /Obscure/ }));
  await act(async () => slow.resolve(library([entry("Alpha"), fallout, obscure, mine])));
  expect(title()).toBe("Obscure Game");
  fireEvent.click(screen.getByRole("button", { name: "Refresh lists" }));
  await waitFor(() => expect(screen.getByRole("status").textContent).toContain("Lists refreshed"));
  expect(invoke).toHaveBeenCalledWith("refresh_lists", { force: true });
});

test("shows a load error with a retry", async () => {
  const ok = handlers.get_library;
  handlers.get_library = () => Promise.reject("Disk unreadable");
  render(<App />);
  expect((await screen.findByRole("alert")).textContent).toContain("Disk unreadable");
  handlers.get_library = ok;
  fireEvent.click(screen.getByRole("button", { name: "Try again" }));
  expect(await screen.findAllByRole("option")).toHaveLength(3);
});

test("keeps games on screen when a rescan fails, and retries", async () => {
  await start();
  const ok = handlers.get_library;
  handlers.get_library = () => Promise.reject("Scan failed");
  fireEvent.click(screen.getByRole("button", { name: "Rescan" }));
  expect((await screen.findByRole("alert")).textContent).toContain("Scan failed");
  expect(options()).toHaveLength(3);
  handlers.get_library = ok;
  fireEvent.click(screen.getByRole("button", { name: "Try again" }));
  await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
});

test("explains an empty library and shows warnings", async () => {
  const empty = library([], { warnings: [{ source: "Heroic", message: "installed.json is damaged" }] });
  handlers.get_library = handlers.refresh_lists = () => empty;
  render(<App />);
  expect(await screen.findByText("No installed games found")).toBeTruthy();
  expect(screen.getByText(/installed.json is damaged/)).toBeTruthy();
  expect(screen.getAllByRole("button", { name: "Add game" }).length).toBeGreaterThan(0);
});

test("changes theme and density independently and remembers them", async () => {
  await start();
  fireEvent.click(screen.getByRole("radio", { name: "Night" }));
  fireEvent.click(screen.getByRole("radio", { name: "Compact" }));
  expect(document.documentElement.dataset.theme).toBe("night");
  expect(document.documentElement.dataset.density).toBe("compact");
  expect(loadPrefs()).toMatchObject({ theme: "night", density: "compact" });
});

test("hides and reorders sections and remembers them", async () => {
  await start();
  const headings = () => screen.getAllByRole("heading", { level: 3 }).map((h) => h.textContent);
  expect(headings()).toEqual(["Standout mods", "Mod sites", "Search elsewhere"]);
  fireEvent.click(screen.getByRole("button", { name: "Sections" }));
  fireEvent.click(screen.getByRole("button", { name: "Move Mod sites up" }));
  fireEvent.click(screen.getByRole("checkbox", { name: "Search elsewhere" }));
  expect(headings()).toEqual(["Mod sites", "Standout mods"]);
  expect(loadPrefs().sections.map((s) => [s.id, s.visible])).toEqual([
    ["site", true],
    ["standout", true],
    ["search", false],
  ]);
});

test("falls back to default view settings for bad stored values", () => {
  for (const bad of ["not json", "null", '{"theme":"neon","density":3,"sections":"x"}']) {
    localStorage.setItem(PREFS_KEY, bad);
    expect(loadPrefs()).toEqual(DEFAULT_PREFS);
  }
  localStorage.setItem(PREFS_KEY, '{"theme":"day","sections":[{"id":"search","visible":false},{"id":"bogus"}]}');
  expect(loadPrefs()).toEqual({
    ...DEFAULT_PREFS,
    theme: "day",
    sections: [
      { id: "search", visible: false },
      { id: "standout", visible: true },
      { id: "site", visible: true },
    ],
  });
});
