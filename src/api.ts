import { invoke, isTauri } from "@tauri-apps/api/core";

export async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  // Plain browsers get sample data while developing. The branch is removed from release builds.
  if (import.meta.env.DEV && !isTauri()) {
    const { preview } = await import("./preview");
    return preview(command, args) as Promise<T>;
  }
  return invoke<T>(command, args);
}
