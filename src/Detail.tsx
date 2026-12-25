import { hostOf, number, storeLabel } from "./format";
import { OpenIcon, SearchIcon } from "./icons";
import { SECTION_NAMES, type Prefs } from "./prefs";
import type { GameEntry, ModLink } from "./types";

function LinkRow({ link, onOpen }: { link: ModLink; onOpen: (url: string) => void }) {
  const search = link.kind === "search";
  const host = hostOf(link.url);
  // Steam Workshop without a confirmed page is titled "Check Steam Workshop".
  const action = !search ? "Open page" : link.title.startsWith("Check") ? "Check" : "Search";
  return (
    <li className="link">
      <div className="link-text">
        <span className="link-title">{link.title}</span>
        {link.description && <span className="muted">{link.description}</span>}
        {link.modCount !== null && <span className="muted">{number.format(link.modCount)} mods</span>}
      </div>
      <span className="host muted">{host}</span>
      <button
        className={search ? "quiet" : "primary"}
        aria-label={search ? `${link.title} on ${host}` : `${action}: ${link.title} on ${host}`}
        onClick={() => onOpen(link.url)}
      >
        {search ? <SearchIcon /> : <OpenIcon />}
        {action}
      </button>
    </li>
  );
}

interface Props {
  entry: GameEntry;
  sections: Prefs["sections"];
  onOpen: (url: string) => void;
  onRemove: () => void;
  removing: boolean;
}

export function Detail({ entry, sections, onOpen, onRemove, removing }: Props) {
  const { game, links } = entry;
  return (
    <>
      <header className="game-head">
        <div>
          <h2>{game.name}</h2>
          <p className="muted">{storeLabel(game)}</p>
        </div>
        {game.store === "manual" && (
          <button onClick={onRemove} disabled={removing}>
            Remove game
          </button>
        )}
      </header>
      {links.every((l) => l.kind === "search") && <p className="note">No confirmed mod pages yet</p>}
      {sections.every((s) => !s.visible) && <p className="note">All sections are hidden. Turn one on under Sections.</p>}
      {sections.map(({ id, visible }) => {
        const own = links.filter((l) => l.kind === id);
        if (!visible || !own.length) return null;
        return (
          <section key={id} aria-labelledby={`section-${id}`}>
            <h3 id={`section-${id}`}>{SECTION_NAMES[id]}</h3>
            <ul>
              {own.map((link) => (
                <LinkRow key={`${link.url} ${link.title}`} link={link} onOpen={onOpen} />
              ))}
            </ul>
          </section>
        );
      })}
    </>
  );
}
