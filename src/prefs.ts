export type Theme = "system" | "day" | "night";
export type Density = "comfortable" | "compact";
export type SectionId = "standout" | "site" | "search";

export interface Prefs {
  theme: Theme;
  density: Density;
  sections: { id: SectionId; visible: boolean }[];
}

export const PREFS_KEY = "mod-central.view";

export const SECTION_NAMES: Record<SectionId, string> = {
  standout: "Standout mods",
  site: "Mod sites",
  search: "Search elsewhere",
};

export const DEFAULT_PREFS: Prefs = {
  theme: "system",
  density: "comfortable",
  sections: [
    { id: "standout", visible: true },
    { id: "site", visible: true },
    { id: "search", visible: true },
  ],
};

export function loadPrefs(): Prefs {
  let stored: Partial<Record<keyof Prefs, unknown>> = {};
  try {
    stored = JSON.parse(localStorage.getItem(PREFS_KEY) ?? "{}") ?? {};
  } catch {
    // Unreadable settings are replaced by the defaults.
  }
  const sections: Prefs["sections"] = [];
  const add = (id: unknown, visible: unknown) => {
    const known = DEFAULT_PREFS.sections.find((s) => s.id === id);
    if (known && !sections.some((s) => s.id === id)) sections.push({ id: known.id, visible: visible !== false });
  };
  if (Array.isArray(stored.sections)) for (const s of stored.sections) add(s?.id, s?.visible);
  for (const s of DEFAULT_PREFS.sections) add(s.id, s.visible);
  return {
    theme: stored.theme === "day" || stored.theme === "night" ? stored.theme : "system",
    density: stored.density === "compact" ? "compact" : "comfortable",
    sections,
  };
}

export function savePrefs(prefs: Prefs) {
  try {
    localStorage.setItem(PREFS_KEY, JSON.stringify(prefs));
  } catch {
    // Storage can be full or blocked; the view still changes for this session.
  }
}
