import type { ArgsOf, CommandName, EventName, Events, ResultOf, Unlisten } from "./contract";
import { IpcError } from "./errors";

type Handler<C extends CommandName> = (args: ArgsOf<C>) => ResultOf<C> | Promise<ResultOf<C>>;
type Handlers = { [C in CommandName]?: Handler<C> };
type Listener<E extends EventName> = (payload: Events[E]) => void;

/**
 * Serves commands and events in memory when the app runs outside tauri: a browser, vitest,
 * or screenshot runs. Events matter as much as commands, since pages refetch on them.
 */
export class PreviewRuntime {
  private handlers: Handlers;
  private listeners = new Map<EventName, Set<(payload: never) => void>>();

  constructor(handlers: Handlers = {}) {
    this.handlers = { ...handlers };
  }

  handle<C extends CommandName>(command: C, handler: Handler<C>): void {
    (this.handlers as Record<string, unknown>)[command] = handler;
  }

  async invoke<C extends CommandName>(command: C, args: ArgsOf<C>): Promise<ResultOf<C>> {
    const handler = this.handlers[command] as Handler<C> | undefined;
    if (!handler) throw new IpcError(command, "unavailable", "no preview handler");
    return handler(args);
  }

  listen<E extends EventName>(event: E, listener: Listener<E>): Unlisten {
    const set = this.listeners.get(event) ?? new Set();
    set.add(listener as (payload: never) => void);
    this.listeners.set(event, set);
    return () => set.delete(listener as (payload: never) => void);
  }

  emit<E extends EventName>(event: E, payload: Events[E]): void {
    for (const listener of this.listeners.get(event) ?? []) {
      (listener as Listener<E>)(payload);
    }
  }
}

export const previewFixtures: Handlers = {
  app_info: () => ({ version: "preview", schemaVersion: 1 }),
};
