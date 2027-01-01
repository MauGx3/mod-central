import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { age, hostOf, number, storeLabel } from "./format";
import type { InstalledGame, Store } from "./types";

const game = (store: Store, launcher: string | null = null): InstalledGame => ({
  id: `${store}:example`,
  name: "Example",
  store,
  storeId: "example",
  installDir: null,
  launcher,
  hasWorkshopData: false,
});

describe("storeLabel", () => {
  test("labels every store when launcher is absent", () => {
    const labels: Record<Store, string> = {
      steam: "Steam",
      gog: "GOG",
      epic: "Epic",
      lutris: "Lutris",
      manual: "Added by you",
    };
    for (const store of Object.keys(labels) as Store[]) {
      expect(storeLabel(game(store))).toBe(labels[store]);
      expect(storeLabel(game(store, null))).toBe(labels[store]);
    }
  });

  test("treats an empty launcher as absent", () => {
    expect(storeLabel(game("steam", ""))).toBe("Steam");
    expect(storeLabel(game("manual", ""))).toBe("Added by you");
  });

  test("appends the launcher when present", () => {
    expect(storeLabel(game("gog", "Heroic"))).toBe("GOG (Heroic)");
    expect(storeLabel(game("epic", "Heroic"))).toBe("Epic (Heroic)");
    expect(storeLabel(game("steam", "Heroic"))).toBe("Steam (Heroic)");
  });
});

describe("hostOf", () => {
  test("extracts the host from HTTPS URLs with a path, query, or port", () => {
    expect(hostOf("https://fallout4london.com/")).toBe("fallout4london.com");
    expect(hostOf("https://www.nexusmods.com/fallout4")).toBe("www.nexusmods.com");
    expect(hostOf("https://www.moddb.com/search?q=Fallout%204")).toBe("www.moddb.com");
    expect(hostOf("https://cdn.example.com:8443/mods/fallout?tab=files")).toBe("cdn.example.com:8443");
  });

  test("returns the input verbatim for invalid URLs", () => {
    expect(hostOf("not a url")).toBe("not a url");
    expect(hostOf("")).toBe("");
  });
});

describe("age", () => {
  // Whole-second instant so minute rounding stays exact.
  const NOW_MS = Date.UTC(2026, 5, 15, 12, 0, 0);
  const NOW_S = NOW_MS / 1000;
  const ago = (seconds: number) => NOW_S - seconds;

  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(NOW_MS);
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  test("returns built in for a null timestamp", () => {
    expect(age(null)).toBe("built in");
  });

  test("clamps current and future timestamps to this minute", () => {
    expect(age(NOW_S)).toBe("this minute");
    expect(age(NOW_S + 120)).toBe("this minute");
  });

  test("formats the minute range, including the -59 minute boundary", () => {
    expect(age(ago(5 * 60))).toBe("5 minutes ago");
    expect(age(ago(59 * 60))).toBe("59 minutes ago");
  });

  test("formats the hour range from -60 minutes through -47 hours", () => {
    expect(age(ago(60 * 60))).toBe("1 hour ago");
    expect(age(ago(47 * 60 * 60))).toBe("47 hours ago");
  });

  test("formats the day range from -48 hours onward", () => {
    expect(age(ago(48 * 60 * 60))).toBe("2 days ago");
    expect(age(ago(5 * 24 * 60 * 60))).toBe("5 days ago");
  });
});

describe("number", () => {
  // `number` is `new Intl.NumberFormat()` with the runtime default locale, so
  // exact grouping characters vary by environment. Compare against the same
  // constructor the helper uses, matching App.test.tsx.
  test("formats counts with the runtime default NumberFormat", () => {
    const runtime = new Intl.NumberFormat();
    expect(number).toBeInstanceOf(Intl.NumberFormat);
    expect(number.format(0)).toBe(runtime.format(0));
    expect(number.format(1000)).toBe(runtime.format(1000));
    expect(number.format(79383)).toBe(runtime.format(79383));
  });
});
