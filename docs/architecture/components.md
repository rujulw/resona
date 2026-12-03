# component view

the modules of resona v2 and the dependencies allowed between them. an arrow means "may call".
anything without an arrow is not allowed, and a new arrow needs a reason in the pr that adds it.

```mermaid
flowchart TB
    subgraph client[react client]
        pages[pages and components]
        queries[tanstack query cache]
        progress[progress store]
        pages --> queries
        pages --> progress
    end

    subgraph core[rust core]
        commands[commands]
        events[events]

        subgraph domain[domain modules]
            library[library]
            catalog[catalog]
            enrichment[enrichment]
            media[media]
            search[search]
            playback[playback]
            collections[collections]
            insights[insights]
        end

        db[(db: one sqlite connection)]
    end

    subgraph learner[insights learner, python]
        train[train and evaluate]
    end

    queries -- invoke --> commands
    events -.->|"change events"| queries
    events -.->|"progress"| progress
    media -.->|"resona://art"| pages

    commands --> library
    commands --> catalog
    commands --> enrichment
    commands --> search
    commands --> playback
    commands --> collections
    commands --> insights
    commands --> media

    library --> catalog
    library --> media
    enrichment --> catalog
    enrichment --> media
    search --> catalog
    playback --> insights
    insights --> catalog

    domain --> db
    domain --> events

    insights -.->|"pick table csv"| train
    train -.->|"model.json"| insights
```

## modules

| module | owns |
|---|---|
| `library` | folder watcher, startup reconcile, incremental scan, tag reading, track identity |
| `catalog` | artists, albums, credits and roles, title cleanup, user overrides |
| `enrichment` | opt-in lookup queue, providers, rate limit and retry (adr 0002) |
| `media` | content-addressed artwork store, thumbnail sizes, the `resona://` protocol |
| `search` | fts5 index upkeep and ranking |
| `playback` | transport thread, queue, play and skip event recording |
| `collections` | playlists and their ordering |
| `insights` | analytics queries, pick table export, tree walking for automatic picks |
| `commands` | thin tauri commands, one file per domain |
| `events` | typed event names and payloads |
| `db` | the single sqlite connection, migrations, transactions |

## rules
- commands hold no logic. they parse arguments, call one module, and map errors.
- only `events` and `media`'s protocol handler import tauri, so every domain module can be
  tested without a running app.
- domain modules never call `commands` or each other outside the arrows above.
- the client never reads progress through tanstack query. ticks go to the progress store, so
  only the progress bar and the player view re-render (NFR-04).
