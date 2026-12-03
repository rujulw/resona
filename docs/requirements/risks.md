# risk register

the risks most likely to slip v2.0.0 past 2027-01-10, rated before any code exists.
likelihood and impact are low, medium, or high. each risk names the milestone that owns its
mitigation, and the register is reviewed at every alpha release.

| id | risk | likelihood | impact | mitigation | owner |
|---|---|---|---|---|---|
| R-01 | native audio transport. seeking, device changes, or end-of-track handling misbehave on the rodio thread, and playback either stalls or skips. | medium | high | the transport is a state machine with one command channel, designed before code and covered by command tests. the v1 thread is the starting point, so the core loop is already proven. | M5 playback |
| R-02 | file watching edge cases. editors that save through temp files, bulk moves, and external drives that unmount produce event storms or missed changes. | high | medium | events are debounced into batches, and every launch runs a full reconcile against the database, so a missed event is corrected on the next start at the latest. | M4 library |
| R-03 | track identity collisions. two files with identical audio, or a retag that changes the audio hash, merge or split play history. | low | high | the hash covers audio frames only and skips tag blocks. duplicates share one track with several file rows, and a test fixture covers retagging and duplicate copies. | M4 library |
| R-04 | python sidecar packaging. the insights learner cannot be bundled into the app, or the bundle is too large to ship. | medium | high | inference never depends on python: rust walks the exported `model.json`, so the app plays and picks without the sidecar. packaging is tried early with a stub learner, and the fallback is a separate cli the listener runs to retrain. | M11 insights model |
| R-05 | gesture physics on the turntable. hold and drag feel laggy or fight the transport, and the record stops feeling like a record. | medium | medium | gestures send rate and seek commands through the same transport channel, so the audio side stays simple. the feel is tuned in the ui with spring constants, separate from playback logic. | M8 playlists and turntable |
| R-06 | schedule. thirteen milestones in six weeks leave little room for slip, with two planned days off. | high | medium | one issue per working day, and anything outside the srs stays out of scope. if a milestone slips, the artist photo lookup (US-CAT-03) is the first to move to a 2.x release, since nothing else depends on it. | every milestone |
