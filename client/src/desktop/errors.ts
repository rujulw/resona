import type { IpcErrorKind } from "./contract";

export class IpcError extends Error {
  readonly kind: IpcErrorKind;
  readonly command: string;

  constructor(command: string, kind: IpcErrorKind, message: string) {
    super(`${command}: ${message}`);
    this.name = "IpcError";
    this.kind = kind;
    this.command = command;
  }
}

const KINDS: readonly IpcErrorKind[] = ["not_found", "invalid_input", "io", "database", "unavailable"];

/** Turns whatever a command rejected with into an IpcError. */
export function toIpcError(command: string, raw: unknown): IpcError {
  if (raw instanceof IpcError) return raw;
  if (typeof raw === "object" && raw !== null && "kind" in raw && "message" in raw) {
    const { kind, message } = raw as { kind: unknown; message: unknown };
    if (typeof kind === "string" && (KINDS as readonly string[]).includes(kind)) {
      return new IpcError(command, kind as IpcErrorKind, String(message));
    }
  }
  return new IpcError(command, "unavailable", raw instanceof Error ? raw.message : String(raw));
}
