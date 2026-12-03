import { invoke as tauriInvoke, isTauri } from "@tauri-apps/api/core";
import { listen as tauriListen } from "@tauri-apps/api/event";
import type { ArgsOf, CommandName, EventName, Events, ResultOf, Unlisten } from "./contract";
import { toIpcError } from "./errors";
import { PreviewRuntime, previewFixtures } from "./preview";

export interface DesktopRuntime {
  invoke<C extends CommandName>(command: C, args: ArgsOf<C>): Promise<ResultOf<C>>;
  listen<E extends EventName>(event: E, listener: (payload: Events[E]) => void): Promise<Unlisten>;
}

const tauriRuntime: DesktopRuntime = {
  async invoke(command, args) {
    try {
      return await tauriInvoke(command, args);
    } catch (raw) {
      throw toIpcError(command, raw);
    }
  },
  listen(event, listener) {
    return tauriListen(event, (e) => listener(e.payload as Events[typeof event]));
  },
};

export function previewRuntime(preview: PreviewRuntime): DesktopRuntime {
  return {
    async invoke(command, args) {
      try {
        return await preview.invoke(command, args);
      } catch (raw) {
        throw toIpcError(command, raw);
      }
    },
    async listen(event, listener) {
      return preview.listen(event, listener);
    },
  };
}

export const preview = new PreviewRuntime(previewFixtures);

let active: DesktopRuntime = isTauri() ? tauriRuntime : previewRuntime(preview);

/** Swaps the runtime, for tests. Returns a function that restores the previous one. */
export function swapRuntime(runtime: DesktopRuntime): () => void {
  const previous = active;
  active = runtime;
  return () => {
    active = previous;
  };
}

/** The only way the client calls a command. */
export function invoke<C extends CommandName>(command: C, args: ArgsOf<C>): Promise<ResultOf<C>> {
  return active.invoke(command, args);
}

/** The only way the client subscribes to an event. */
export function listen<E extends EventName>(event: E, listener: (payload: Events[E]) => void): Promise<Unlisten> {
  return active.listen(event, listener);
}
