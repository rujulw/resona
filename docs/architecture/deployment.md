# deployment view

where each part of resona runs on the listener's mac and what it reads or writes. everything is
on one machine; the network is only reached when the photo lookup is on (adr 0002).

```mermaid
flowchart LR
    subgraph mac["listener's mac (macOS 14+, apple silicon)"]
        subgraph app["resona.app process (tauri)"]
            main["main thread: commands and events"]
            transport["transport thread: rodio output"]
            watcher["watcher thread: fsevents, debounced"]
            worker["lookup worker: rate limited queue"]
        end

        webview["webview process (wkwebview): react client"]

        learner["insights process (python sidecar): short lived, exits after a retrain"]

        subgraph data["app data directory"]
            db[("resona.db: sqlite, wal mode")]
            art[("artwork/: content-addressed webp")]
            model[("model.json: exported tree")]
            picks[("picks.csv: pick table")]
        end

        music[("music folders: read only")]
    end

    providers{{"musicbrainz, wikidata, cover art archive"}}

    webview <-->|"ipc"| main
    webview -->|"resona://art"| art
    main --> db
    transport -->|"play events"| main
    watcher --> music
    watcher -->|"changes"| main
    transport --> music
    main -->|"export"| picks
    main -->|"spawn"| learner
    picks -->|"read"| learner
    learner -->|"write"| model
    main -->|"load"| model
    worker -.->|"opt-in only"| providers
    worker --> art
    worker -->|"results"| main
```

## notes
- the app process owns the only sqlite connection. other threads send it work instead of
  opening their own, so writes never contend.
- the transport thread reads audio straight from the music folders. nothing is copied into the
  app data directory except artwork thumbnails.
- the insights process is started by the app, reads `picks.csv`, writes `model.json`, and exits.
  the app reloads the tree when the file changes. playback never waits on python.
