import { afterEach, describe, expect, it, vi } from "vitest";
import { IpcError, PreviewRuntime, invoke, listen, previewRuntime, swapRuntime } from ".";

let restore: (() => void) | undefined;
afterEach(() => restore?.());

function withPreview(preview: PreviewRuntime) {
  restore = swapRuntime(previewRuntime(preview));
}

describe("invoke", () => {
  it("returns the command result", async () => {
    withPreview(new PreviewRuntime({ app_info: () => ({ version: "2.0.0", schemaVersion: 1 }) }));

    await expect(invoke("app_info", {})).resolves.toEqual({ version: "2.0.0", schemaVersion: 1 });
  });

  it("turns a { kind, message } rejection into an IpcError", async () => {
    withPreview(
      new PreviewRuntime({
        app_info: () => {
          throw { kind: "not_found", message: "album not found" };
        },
      }),
    );

    const error = await invoke("app_info", {}).catch((e: unknown) => e);

    expect(error).toBeInstanceOf(IpcError);
    expect(error).toMatchObject({ kind: "not_found", command: "app_info" });
  });

  it("reports a command with no preview handler as unavailable", async () => {
    withPreview(new PreviewRuntime());

    await expect(invoke("app_info", {})).rejects.toMatchObject({ kind: "unavailable" });
  });

  it("maps an unknown error shape to unavailable instead of trusting it", async () => {
    withPreview(
      new PreviewRuntime({
        app_info: () => {
          throw { kind: "made_up", message: "?" };
        },
      }),
    );

    await expect(invoke("app_info", {})).rejects.toMatchObject({ kind: "unavailable" });
  });
});

describe("listen", () => {
  it("delivers emitted events until unlistened", async () => {
    const preview = new PreviewRuntime();
    withPreview(preview);
    const seen = vi.fn();

    const unlisten = await listen("catalog://changed", seen);
    preview.emit("catalog://changed", { trackIds: ["t1"], albumIds: [], artistIds: [] });
    unlisten();
    preview.emit("catalog://changed", { trackIds: ["t2"], albumIds: [], artistIds: [] });

    expect(seen).toHaveBeenCalledTimes(1);
    expect(seen).toHaveBeenCalledWith({ trackIds: ["t1"], albumIds: [], artistIds: [] });
  });

  it("only delivers events to listeners of that event", async () => {
    const preview = new PreviewRuntime();
    withPreview(preview);
    const progress = vi.fn();

    await listen("playback://progress", progress);
    preview.emit("library://scan-progress", { scanned: 1, total: 2 });

    expect(progress).not.toHaveBeenCalled();
  });
});

describe("default runtime", () => {
  it("falls back to the preview runtime outside tauri", async () => {
    await expect(invoke("app_info", {})).resolves.toMatchObject({ version: "preview" });
  });
});
