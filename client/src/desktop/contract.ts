// The ipc contract. Mirrors the rust commands and events; see docs/architecture/ipc.md.

export type IpcErrorKind = "not_found" | "invalid_input" | "io" | "database" | "unavailable";

export interface AppInfo {
  version: string;
  schemaVersion: number;
}

/** Every command: its arguments and its result. */
export interface Commands {
  app_info: { args: Record<string, never>; result: AppInfo };
}

/** Every event the core emits, with its payload. */
export interface Events {
  "catalog://changed": { trackIds: string[]; albumIds: string[]; artistIds: string[] };
  "library://scan-progress": { scanned: number; total: number };
  "playback://progress": { trackId: string; positionMs: number; durationMs: number };
}

export type CommandName = keyof Commands;
export type EventName = keyof Events;
export type ArgsOf<C extends CommandName> = Commands[C]["args"];
export type ResultOf<C extends CommandName> = Commands[C]["result"];
export type Unlisten = () => void;
