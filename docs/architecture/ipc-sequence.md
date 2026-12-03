# ipc round trips

two flows cover every exchange between the client and the core. a command is a request with
one answer. an event is pushed by the core and turns into a refetch through the same commands.

```mermaid
sequenceDiagram
    autonumber
    participant UI as page
    participant Q as query cache
    participant D as desktop runtime
    participant C as rust command
    participant M as domain module
    participant E as events

    Note over UI,M: command: read an album
    UI->>Q: useQuery(['album', id])
    Q->>D: invoke('get_album', { id })
    D->>C: tauri ipc
    C->>M: catalog.get(id)
    M-->>C: Album or error
    C-->>D: json or { kind, message }
    D-->>Q: Album, or throws IpcError
    Q-->>UI: render

    Note over UI,E: event: the library changed on disk
    M->>E: emit catalog://changed { albumIds }
    E-->>D: event
    D-->>Q: invalidate ['album', id] for each id
    Q->>D: invoke('get_album', { id })
    D-->>Q: fresh Album
    Q-->>UI: re-render
```

progress ticks skip the cache: `playback://progress` goes from the runtime straight into the
progress store, so only the progress bar and the player view re-render.
