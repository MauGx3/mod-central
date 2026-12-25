import { memo, useEffect, useRef, type KeyboardEvent } from "react";
import { storeLabel } from "./format";
import type { GameEntry } from "./types";

const Row = memo(function Row({ entry, selected, tabbable }: { entry: GameEntry; selected: boolean; tabbable: boolean }) {
  const pages = entry.links.filter((l) => l.kind !== "search").length;
  return (
    <div
      role="option"
      className="row"
      data-id={entry.game.id}
      aria-selected={selected}
      tabIndex={tabbable ? 0 : -1}
      title={entry.game.name}
    >
      <span className="name">{entry.game.name}</span>
      <span className="store">{storeLabel(entry.game)}</span>
      <span className="pages">
        {pages || <span aria-hidden="true">–</span>}
        <span className="sr-only">{pages ? ` confirmed ${pages === 1 ? "link" : "links"}` : "no confirmed links"}</span>
      </span>
    </div>
  );
});

interface Props {
  entries: GameEntry[];
  selectedId: string | null;
  onSelect: (id: string) => void;
}

export function GameList({ entries, selectedId, onSelect }: Props) {
  const list = useRef<HTMLDivElement>(null);
  const selectedIndex = entries.findIndex((e) => e.game.id === selectedId);
  const rows = () => list.current!.children as HTMLCollectionOf<HTMLElement>;

  useEffect(() => {
    if (selectedIndex >= 0) rows()[selectedIndex]?.scrollIntoView?.({ block: "nearest" });
  }, [selectedIndex]);

  function onKeyDown(event: KeyboardEvent) {
    const row = (event.target as HTMLElement).closest<HTMLElement>("[role=option]");
    if (!row) return;
    // Step from the focused row, which a search can separate from the selected one.
    const current = Array.prototype.indexOf.call(rows(), row);
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      return onSelect(row.dataset.id!);
    }
    const to = { ArrowUp: current - 1, ArrowDown: current + 1, PageUp: current - 10, PageDown: current + 10, Home: 0, End: entries.length - 1 }[
      event.key
    ];
    if (to === undefined) return;
    event.preventDefault();
    const index = Math.min(Math.max(to, 0), entries.length - 1);
    onSelect(entries[index].game.id);
    rows()[index].focus();
  }

  return (
    <div
      ref={list}
      role="listbox"
      aria-label="Installed games"
      className="list"
      onKeyDown={onKeyDown}
      onClick={(event) => {
        const row = (event.target as HTMLElement).closest<HTMLElement>("[role=option]");
        if (row) onSelect(row.dataset.id!);
      }}
    >
      {entries.map((entry, i) => (
        <Row
          key={entry.game.id}
          entry={entry}
          selected={i === selectedIndex}
          tabbable={i === Math.max(selectedIndex, 0)}
        />
      ))}
    </div>
  );
}
