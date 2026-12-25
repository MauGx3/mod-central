// Mirrors src-tauri/src/model.rs.

export type Store = "steam" | "gog" | "epic" | "lutris" | "manual";

export interface InstalledGame {
  /** For example "steam:377160". */
  id: string;
  name: string;
  store: Store;
  storeId: string | null;
  installDir: string | null;
  /** For example "Heroic". */
  launcher: string | null;
  hasWorkshopData: boolean;
}

export interface ScanWarning {
  source: string;
  message: string;
}

export interface ScanResult {
  games: InstalledGame[];
  warnings: ScanWarning[];
}

export type LinkKind = "standout" | "site" | "search";

export interface ModLink {
  kind: LinkKind;
  site: string;
  title: string;
  description: string | null;
  url: string;
  modCount: number | null;
}

export interface GameEntry {
  game: InstalledGame;
  links: ModLink[];
}

export interface ListStatus {
  /** Unix seconds. */
  nexusUpdatedAt: number | null;
  /** Unix seconds. */
  catalogueUpdatedAt: number | null;
  message: string | null;
}

export interface Library {
  entries: GameEntry[];
  warnings: ScanWarning[];
  lists: ListStatus;
}
