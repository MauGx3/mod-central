import { useCallback, useRef, useState } from "react";
import { call } from "./api";
import type { Library } from "./types";

export interface Failure {
  message: string;
  retry: () => void;
}

/**
 * Holds the library. Results from scans and refreshes that were started before a
 * game was added or removed are thrown away and read again, so old never replaces new.
 */
export function useLibrary() {
  const [library, setLibrary] = useState<Library | null>(null);
  const [failure, setFailure] = useState<Failure | null>(null);
  const [status, setStatus] = useState("");
  const [busy, setBusy] = useState({ scan: false, refresh: false, change: false });
  const changes = useRef(0);
  const change = useRef<Promise<unknown>>(Promise.resolve());
  const requests = useRef(0);
  const applied = useRef(0);

  const read = useCallback(async (command: string, args?: Record<string, unknown>) => {
    let request = ++requests.current;
    let seen = changes.current;
    let result = await call<Library>(command, args);
    while (seen !== changes.current || request < applied.current) {
      await change.current;
      request = ++requests.current;
      seen = changes.current;
      result = await call<Library>("get_library");
    }
    applied.current = request;
    setLibrary(result);
    return result;
  }, []);

  const refresh = useCallback(
    async (force: boolean) => {
      setFailure(null);
      setStatus("Refreshing lists…");
      setBusy((b) => ({ ...b, refresh: true }));
      try {
        const result = await read("refresh_lists", { force });
        setStatus(result.lists.message ?? (force ? "Lists refreshed." : "Lists are up to date."));
      } catch (error) {
        setStatus("");
        setFailure({ message: `Could not refresh the lists. ${error}`, retry: () => void refresh(force) });
      } finally {
        setBusy((b) => ({ ...b, refresh: false }));
      }
    },
    [read],
  );

  const scan = useCallback(
    async function scan(thenRefresh: boolean) {
      setFailure(null);
      setBusy((b) => ({ ...b, scan: true }));
      try {
        const result = await read("get_library");
        if (thenRefresh) void refresh(false);
        else setStatus(`Rescan found ${new Intl.NumberFormat().format(result.entries.length)} games.`);
      } catch (error) {
        setFailure({ message: `Could not scan for games. ${error}`, retry: () => void scan(thenRefresh) });
      } finally {
        setBusy((b) => ({ ...b, scan: false }));
      }
    },
    [read, refresh],
  );

  /** Adds or removes a game. Rejects with the backend's reason. */
  const mutate = useCallback(async (command: string, args: Record<string, unknown>) => {
    changes.current++;
    setBusy((b) => ({ ...b, change: true }));
    const running = call<Library>(command, args);
    change.current = running.catch(() => {});
    try {
      const result = await running;
      applied.current = ++requests.current;
      setLibrary(result);
      return result;
    } finally {
      changes.current++;
      setBusy((b) => ({ ...b, change: false }));
    }
  }, []);

  return { library, failure, setFailure, status, setStatus, busy, refresh, scan, mutate };
}
