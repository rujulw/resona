# use case model

the use cases resona v2.0.0 supports, drawn from the stories in [srs.md](srs.md). the listener
is the primary actor. the local library and the metadata service are secondary actors: resona
reacts to the library's file changes and calls the metadata service, but neither one starts a
use case of its own.

```mermaid
flowchart LR
    listener((listener))

    subgraph resona
        direction TB
        UC01([UC-01 manage library folders])
        UC02([UC-02 sync library changes])
        UC03([UC-03 browse the catalog])
        UC04([UC-04 control playback])
        UC05([UC-05 manage the queue])
        UC06([UC-06 continue with an automatic pick])
        UC07([UC-07 search the library])
        UC08([UC-08 manage playlists])
        UC09([UC-09 use the turntable player])
        UC10([UC-10 view listening stats])
        UC11([UC-11 import listening history])
        UC12([UC-12 fetch artist photos])
        UC13([UC-13 enable learned picks])
    end

    library[(local library)]
    metadata{{metadata service}}

    listener --- UC01
    listener --- UC03
    listener --- UC04
    listener --- UC05
    listener --- UC07
    listener --- UC08
    listener --- UC09
    listener --- UC10
    listener --- UC11
    listener --- UC12
    listener --- UC13

    UC01 --- library
    UC02 --- library
    UC12 --- metadata

    UC01 -. include .-> UC02
    UC06 -. extend .-> UC05
    UC12 -. extend .-> UC03
```

`include` means the base use case always runs the included one: adding a folder always starts a
sync. `extend` means the extension runs only under a condition: an automatic pick happens only
when the queue runs out, and artist photos are fetched only after the lookup is turned on.
