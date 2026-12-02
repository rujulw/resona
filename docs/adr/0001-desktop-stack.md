# 0001 desktop stack

- status: accepted
- date: 2026-12-02

## context
resona is a desktop player for local files. it has to decode audio natively with low latency
(NFR-04), stay under 300 MB with a 20,000 track library (NFR-05), watch folders on disk
(NFR-07), and run relational queries over play history for analytics and insights. v1 was
already built on tauri and rust; the rebuild re-examines that choice instead of inheriting it.

## decision
tauri 2 with a rust core, a react and typescript client, and sqlite as the only store.

## alternatives
- **electron with node.** ships a full chromium per app, which puts a baseline memory cost on
  the app before any library is loaded and makes NFR-05 hard to meet. node audio bindings are
  also thinner than rust's.
- **native swift and swiftui.** the best fit for macOS alone, but it ties the app to one
  platform for good, while windows and linux builds are planned after v2.0.0.
- **flutter.** one ui toolkit for every platform, but audio and file watching would still need
  native plugins, and the turntable animation work is easier with the web animation stack.
- **an embedded key value store (sled, redb) instead of sqlite.** fast point reads, but top
  tracks per window, joins between plays and tracks, and full text search would all be written
  by hand on top of it.

## consequences
- the webview is the system one (wkwebview on macOS), so memory stays low and the bundle stays
  small.
- every call from the client to the core crosses an ipc boundary, so commands need a typed
  contract (planned in M2).
- sqlite gives migrations, fts5 for search (adr 0006), and sql for analytics in one file. it
  has one writer at a time, so writes go through a single connection owned by the core.
