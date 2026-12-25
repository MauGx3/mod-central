import type { InstalledGame, Store } from "./types";

const STORES: Record<Store, string> = { steam: "Steam", gog: "GOG", epic: "Epic", lutris: "Lutris", manual: "Added by you" };

export const storeLabel = (game: InstalledGame) =>
  game.launcher ? `${STORES[game.store]} (${game.launcher})` : STORES[game.store];

export const number = new Intl.NumberFormat();

export function hostOf(url: string) {
  try {
    return new URL(url).host;
  } catch {
    return url;
  }
}

export function age(seconds: number | null) {
  if (seconds === null) return "built in";
  const relative = new Intl.RelativeTimeFormat("en", { numeric: "auto" });
  const minutes = Math.round((seconds - Date.now() / 1000) / 60);
  if (minutes > -60) return relative.format(Math.min(minutes, 0), "minute");
  if (minutes > -60 * 48) return relative.format(Math.round(minutes / 60), "hour");
  return relative.format(Math.round(minutes / 1440), "day");
}
