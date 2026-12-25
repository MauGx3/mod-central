import { useCallback, useDeferredValue, useEffect, useMemo, useRef, useState } from "react";
import { AddGameDialog } from "./AddGameDialog";
import { call } from "./api";
import { Detail } from "./Detail";
import { age, number } from "./format";
import { GameList } from "./GameList";
import { loadPrefs, savePrefs, type Prefs } from "./prefs";
import { useLibrary } from "./useLibrary";
import { ViewBar } from "./ViewBar";
import "./styles.css";

export default function App() {
  const { library, failure, setFailure, status, setStatus, busy, refresh, scan, mutate } = useLibrary();
  const [prefs, setPrefs] = useState(loadPrefs);
  const [query, setQuery] = useState("");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [adding, setAdding] = useState(false);
  const opener = useRef<HTMLElement | null>(null);
  const addButton = useRef<HTMLButtonElement>(null);
  const started = useRef(false);
  const dialogOpen = useRef(false);
  const searchBox = useRef<HTMLInputElement>(null);
  const focusNext = useRef<(() => HTMLElement | null) | null>(null);

  // Moves focus once the control that had it is gone, and after buttons are enabled again.
  useEffect(() => {
    if (!focusNext.current || busy.change) return;
    const target = focusNext.current();
    focusNext.current = null;
    // Leave it alone if the person has already moved somewhere else.
    // A closed dialog can still hold focus until it is removed.
    const at = document.activeElement;
    if (!at || at === document.body || at.closest("dialog")) target?.focus();
  });

  useEffect(() => {
    if (started.current) return;
    started.current = true;
    void scan(true);
  }, [scan]);

  useEffect(() => {
    const root = document.documentElement;
    if (prefs.theme === "system") delete root.dataset.theme;
    else root.dataset.theme = prefs.theme;
    root.dataset.density = prefs.density;
  }, [prefs]);

  const entries = library?.entries ?? [];
  const selected = entries.find((e) => e.game.id === selectedId) ?? entries[0];
  // Pin the default choice so a later refresh cannot move the selection.
  if (selected && selected.game.id !== selectedId) setSelectedId(selected.game.id);

  const deferredQuery = useDeferredValue(query);
  const visible = useMemo(() => {
    const needle = deferredQuery.trim().toLocaleLowerCase();
    const all = library?.entries ?? [];
    return needle ? all.filter((e) => e.game.name.toLocaleLowerCase().includes(needle)) : all;
  }, [library, deferredQuery]);

  function changePrefs(next: Prefs) {
    setPrefs(next);
    savePrefs(next);
  }

  const open = useCallback(
    async function open(url: string) {
      setFailure(null);
      try {
        await call("open_link", { url });
      } catch (error) {
        setFailure({ message: `Could not open the link. ${error}`, retry: () => void open(url) });
      }
    },
    [setFailure],
  );

  function startAdding() {
    opener.current = document.activeElement as HTMLElement;
    dialogOpen.current = true;
    setAdding(true);
  }

  function stopAdding() {
    dialogOpen.current = false;
    focusNext.current = () => (opener.current?.isConnected ? opener.current : addButton.current);
    setAdding(false);
  }

  async function add(name: string) {
    const before = new Set(entries.map((e) => e.game.id));
    setFailure(null);
    let result;
    try {
      result = await mutate("add_game", { name });
    } catch (error) {
      // Nobody is left to read it in the dialog if that was closed while saving.
      if (!dialogOpen.current) {
        setFailure({ message: `Could not add ${name}. ${error}`, retry: () => void add(name).catch(() => {}) });
      }
      throw error;
    }
    // A scan may have found other games meanwhile, so match what was typed.
    const manual = result.entries.filter((e) => e.game.store === "manual" && e.game.name === name);
    const added = manual.find((e) => !before.has(e.game.id)) ?? manual[0];
    if (added) setSelectedId(added.game.id);
    setQuery("");
    setStatus(`Added ${name}.`);
  }

  const row = (id: string | null) =>
    [...document.querySelectorAll<HTMLElement>("[role=option]")].find((r) => r.dataset.id === id) ?? null;
  const tabbableRow = () => document.querySelector<HTMLElement>('[role=option][tabindex="0"]');

  async function remove(id: string, name: string) {
    const index = visible.findIndex((e) => e.game.id === id);
    const neighbour = (visible[index + 1] ?? visible[index - 1])?.game.id ?? null;
    setFailure(null);
    try {
      await mutate("remove_game", { id });
      focusNext.current = () => row(neighbour) ?? addButton.current;
      setSelectedId((current) => (current === id ? neighbour : current));
      setStatus(`Removed ${name}.`);
    } catch (error) {
      focusNext.current = () => row(id) ?? addButton.current;
      setFailure({ message: `Could not remove the game. ${error}`, retry: () => void remove(id, name) });
    }
  }

  const count =
    visible.length === entries.length
      ? `${number.format(entries.length)} ${entries.length === 1 ? "game" : "games"}`
      : `${number.format(visible.length)} of ${number.format(entries.length)} games`;

  return (
    <div className="app">
      <header className="toolbar">
        <h1>Mod Central</h1>
        <div className="actions">
          <button onClick={() => void scan(false)} disabled={!library || busy.scan || busy.change}>
            Rescan
          </button>
          <button onClick={() => void refresh(true)} disabled={!library || busy.refresh || busy.change}>
            Refresh lists
          </button>
          <button ref={addButton} className="primary" onClick={startAdding} disabled={!library || busy.change}>
            Add game
          </button>
        </div>
      </header>
      <ViewBar prefs={prefs} onChange={changePrefs} />

      <div>
        {failure && library && (
          <div role="alert" className="banner error">
            <span>{failure.message}</span>
            <button onClick={failure.retry}>Try again</button>
            <button
              onClick={() => {
                focusNext.current = () => tabbableRow() ?? searchBox.current ?? addButton.current;
                setFailure(null);
              }}
            >
              Dismiss
            </button>
          </div>
        )}
        {!!library?.warnings.length && (
          <ul className="banner warnings" aria-label="Scan warnings">
            {library.warnings.map((w, i) => (
              <li key={i}>
                <strong>{w.source}:</strong> {w.message}
              </li>
            ))}
          </ul>
        )}
      </div>

      {!library ? (
        <main className="blank">
          {failure ? (
            <>
              <p role="alert">{failure.message}</p>
              <button onClick={failure.retry}>Try again</button>
            </>
          ) : (
            <p>Looking for installed games…</p>
          )}
        </main>
      ) : !entries.length ? (
        <main className="blank">
          <h2>No installed games found</h2>
          <p>
            Mod Central looks in Steam, GOG, Epic, Heroic and Lutris. Add a game by name, or install one and choose
            Rescan.
          </p>
          <button className="primary" onClick={startAdding} disabled={busy.change}>
            Add game
          </button>
        </main>
      ) : (
        <main className="panes">
          <div className="list-pane">
            <div className="search">
              <input
                ref={searchBox}
                type="search"
                aria-label="Search games"
                placeholder="Search games"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key !== "ArrowDown") return;
                  e.preventDefault();
                  const target = tabbableRow();
                  if (!target) return;
                  setSelectedId(target.dataset.id!);
                  target.focus();
                }}
              />
              <p className="muted">{count}</p>
            </div>
            <div className="columns" aria-hidden="true">
              <span>Game</span>
              <span>Store</span>
              <span>Links</span>
            </div>
            {visible.length ? (
              <GameList entries={visible} selectedId={selected.game.id} onSelect={setSelectedId} />
            ) : (
              <div className="no-results">
                <p>No games match this search.</p>
                <button
                  onClick={() => {
                    setQuery("");
                    searchBox.current?.focus();
                  }}
                >
                  Clear search
                </button>
              </div>
            )}
          </div>
          <article className="detail" key={selected.game.id} aria-label="Mod links">
            <Detail
              entry={selected}
              sections={prefs.sections}
              onOpen={open}
              onRemove={() => void remove(selected.game.id, selected.game.name)}
              removing={busy.change}
            />
          </article>
        </main>
      )}

      <footer className="statusbar">
        <span role="status">{status}</span>
        {library && (
          <span className="muted">
            Nexus Mods list: {age(library.lists.nexusUpdatedAt)}. Catalogue: {age(library.lists.catalogueUpdatedAt)}.
          </span>
        )}
      </footer>

      {adding && <AddGameDialog onAdd={add} onClose={stopAdding} />}
    </div>
  );
}
