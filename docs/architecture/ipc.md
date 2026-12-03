# ipc contract

how the react client and the rust core talk. the client calls **commands** and gets one answer
back. the core pushes **events** when something changes. both sides are typed from one contract
in `client/src/desktop/contract.ts`, which mirrors the rust signatures.

## commands
- rust names are `snake_case` verb then noun: `list_albums`, `get_artist`, `play_track`.
  the client calls them by the same name through `invoke`, never through tauri's raw api.
- arguments and results are json with `camelCase` keys (`#[serde(rename_all = "camelCase")]`).
- reads start with `get_` (one item) or `list_` (many). writes use a plain verb: `create_playlist`,
  `rename_playlist`, `seek`.
- every command returns `Result<T, IpcError>`. the error crosses as `{ kind, message }`, where
  `kind` is a stable code the client can branch on (`not_found`, `invalid_input`, `io`,
  `database`) and `message` is for logs.
- commands hold no logic: parse, call one domain module, map the error (see the component view).

## events
- names are `domain://kebab-case`: `catalog://changed`, `library://scan-progress`,
  `playback://state`, `playback://progress`.
- change events carry the ids that changed, never full objects. the client maps each event to
  the query keys it affects and invalidates them, so data is refetched through commands and
  there is one path for reading state.
- `playback://progress` is the exception: it fires several times a second and goes straight to
  the progress store, never through the query cache (NFR-04).

## preview runtime
outside tauri (a plain browser, vitest, screenshots) the same `invoke` and `listen` calls are
served by an in-memory preview runtime. it answers commands from fixtures and can emit events,
so pages that react to events can be built and tested without the desktop app.
