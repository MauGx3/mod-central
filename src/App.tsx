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
    setAdding(true);
  }

  function stopAdding() {
    setAdding(false);
    const back = opener.current?.isConnected ? opener.current : addButton.current;
    // Wait for the dialog to leave the page before moving focus.
    queueMicrotask(() => back?.focus());
  }

  async function add(name: string) {
    const before = new Set(entries.map((e) => e.game.id));
    const result = await mutate("add_game", { name });
    const added = result.entries.find((e) => !before.has(e.game.id));
    if (added) setSelectedId(added.game.id);
    setQuery("");
    setStatus(`Added ${name}.`);
  }

  async function remove(id: string, name: string) {
    const index = entries.findIndex((e) => e.game.id === id);
    const neighbour = (entries[index + 1] ?? entries[index - 1])?.game.id ?? null;
    setFailure(null);
    try {
      await mutate("remove_game", { id });
      setSelectedId((current) => (current === id ? neighbour : current));
      setStatus(`Removed ${name}.`);
      addButton.current?.focus();
    } catch (error) {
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
            <button onClick={() => setFailure(null)}>Dismiss</button>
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
                type="search"
                aria-label="Search games"
                placeholder="Search games"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key !== "ArrowDown") return;
                  e.preventDefault();
                  document.querySelector<HTMLElement>('[role=option][tabindex="0"]')?.focus();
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
                <button onClick={() => setQuery("")}>Clear search</button>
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
