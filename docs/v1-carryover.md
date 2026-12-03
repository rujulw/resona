# v1 carryover

what v2 takes from v1, component by component. **rework** means the v1 code is ported and
changed on the way in, **keep** means it carries over as is, and **drop** means v2 replaces it
with a new design. ported components name the issue that brings them over.

## carried into v2

| component | decision | reason | ported in |
|---|---|---|---|
| native audio transport thread | rework | rodio on its own thread gave low latency and kept playing across pages. progress updates move to a separate channel so a tick only reaches the views that show progress. | M5 playback: port the native transport thread |
| tag normalization helpers | rework | the rules for stripping version clutter from titles and splitting featured artists held up in daily use. they move onto lofty and their output feeds the version tags in v2. | M4 library: index local audio files with tag reading |
| vinyl disc and tonearm | rework | the turntable is the visual identity of the app. it is rebuilt on the v2 design system and gains hold and drag gestures. | M8 playlists and turntable: port the turntable and build focus mode |
| spotify export parser | rework | the standard export format already parses correctly. v2 adds the extended history format and keeps plays for files that are not in the library yet. | M9 analytics: import listening history from spotify exports |
| auto-continue heuristic | rework | its picks are reasonable, which makes it the right baseline. v2 keeps it as the simple rule that learned picks must beat before they are enabled. | M10 insights requirements: build the pick table export and evaluation harness |
| listening history | keep | months of real plays are the training data for insights and should not start from zero. v1 history is imported into the v2 schema. | M9 analytics: import listening history from spotify exports |

## dropped

| component | reason | replaced by |
|---|---|---|
| single root state hook | all app state lived in one hook, so every playback tick re-rendered every view. splitting it would leave nothing of the original, so v2 starts over with server state in tanstack query and playback progress in its own small store. | M3 shell and design system |
| path-derived track ids | a track's id came from its file path, so renaming or moving a file lost its plays and playlist entries. v2 gives each track a stable id and matches files by audio content. | M2 domain model |
| folder-based artist images | artist photos had to be dropped into folders by hand. v2 reads embedded and sidecar art, generates a cover mosaic, and can look photos up online once the listener turns that on. | M6 artwork and catalog |
| per-page substring search | each page filtered its own list by substring, with no accent folding and no ranking. v2 has one global search backed by an fts5 index that ignores accents and tolerates typos. | M7 search |
