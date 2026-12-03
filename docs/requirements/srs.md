# requirements specification

resona v2 is a desktop music player for people who keep their own audio files. this document
lists what v2.0.0 must do as user stories, and the constraints it must meet as non-functional
requirements. issues and pull requests reference stories by id.

## actors

- listener: the only human user of the app.
- local library: one or more folders of audio files on the listener's machine.
- metadata service: musicbrainz and wikidata, contacted only when the listener turns it on.

## user stories

each story follows "as a listener, i want ..., so that ..." and lists the criteria that make it done.

### library

#### US-LIB-01 add library folders
as a listener, i want to point resona at one or more music folders, so that my collection shows
up without copying files anywhere.
- folders are chosen with the native folder picker
- mp3, flac, m4a, and ogg files in nested folders are indexed
- indexing progress is visible while it runs

#### US-LIB-02 keep the library current
as a listener, i want files i add, remove, or rename to show up on their own, so that i never
have to start a rescan.
- changes appear while the app is open, within a few seconds
- changes made while the app was closed are picked up on the next launch

#### US-LIB-03 keep history through renames
as a listener, i want plays and playlist entries to survive renaming, moving, or retagging a
file, so that organizing folders never costs me data.
- a renamed or moved file keeps its plays and playlist entries
- a file that disappears is marked missing while it still has history

#### US-LIB-04 clean titles and credits
as a listener, i want titles without "(live from ...)" or "feat." clutter and artists split
correctly, so that lists are readable and featured artists get credit.
- version details show as a small tag next to the title
- featured artists are listed on their own artist page under appearances

### playback

#### US-PLY-01 play local files
as a listener, i want play, pause, seek, and volume to respond immediately, so that the app
feels like a native player.
- playback keeps going while other pages are open
- seeking lands on the requested position

#### US-PLY-02 queue tracks
as a listener, i want to queue tracks and see what plays next, so that i control the order.
- queue order stays the same until i change it
- the queue survives a restart

#### US-PLY-03 continue when the queue ends
as a listener, i want playback to carry on with a sensible next track when the queue runs out,
so that the music does not stop on its own.
- the next track is chosen without any input
- the chosen track is added to the queue where i can see it

#### US-PLY-04 control playback from the keyboard
as a listener, i want media keys and shortcuts to control playback, so that i can use resona
without switching to its window.
- media keys work while the window is in the background
- space, arrow keys, and cmd+arrow keys work while it is focused

### catalog

#### US-CAT-01 browse artists
as a listener, i want an artist page with their albums and the tracks they appear on, so that i
can explore one artist at a time.
- albums and appearances are listed separately
- every artist has an image: a photo when one is available, otherwise a mosaic of their covers

#### US-CAT-02 browse albums
as a listener, i want an album page with the tracklist, year, and cover, so that i can play or
check an album quickly.
- tracks show clean titles with version tags
- the page picks up the cover's colour

#### US-CAT-03 get artist photos without collecting them
as a listener, i want artist photos fetched for me if i allow it, so that i do not have to
gather images by hand.
- the lookup is off until i turn it on
- settings lists exactly what is sent and to whom

#### US-CAT-04 pick up where i left off
as a listener, i want the home page to start with what i was last listening to, so that resuming
takes one click.
- the last playing context is shown first with its artwork
- recently added music and my current rotation follow it

#### US-CAT-05 move back and forward
as a listener, i want back and forward navigation like a browser, so that i can retrace where i
was.
- back and forward buttons sit in the title bar
- cmd+[ and cmd+], and the mouse side buttons, do the same

### search

#### US-SRC-01 search from anywhere
as a listener, i want one search box that opens from any page, so that finding music is always one
shortcut away.
- cmd+k opens search over the current page
- results are grouped into tracks, artists, albums, and playlists, with a top result first

#### US-SRC-02 forgiving matches
as a listener, i want search to ignore accents, case, and small typos, so that i find what i mean
without typing it exactly.
- "adela" finds "Adéla"
- one wrong or missing letter still finds the right artist

#### US-SRC-03 results shaped by listening
as a listener, i want music i play more often to rank higher among equal matches, so that the
result i want is usually first.
- among equally good matches, more played and more recently played tracks come first

### playlists

#### US-COL-01 create a playlist instantly
as a listener, i want a new playlist to open the moment i create it, so that i can start adding
tracks right away.
- the new, empty playlist opens immediately after creation
- if saving fails, the playlist is removed and an error is shown

#### US-COL-02 edit playlists
as a listener, i want to rename, delete, and reorder playlists and add tracks from search, so that
playlists stay the way i want them.
- tracks reorder by drag and the order is saved
- tracks can be added from search results and from track context menus

### player

#### US-PLR-01 turntable view
as a listener, i want a full player view built around a spinning record, so that the track
playing has the whole window.
- the record label takes its colour from the current artwork
- track details and the next few tracks stay visible next to the turntable

#### US-PLR-02 handle the record
as a listener, i want to hold the record to slow it down and drag it to scrub, so that the
turntable works like one.
- holding the record slows playback to a stop, and letting go brings it back up to speed
- dragging the record moves playback forward or back and coasts briefly on release

### analytics

#### US-ANL-01 see what i play most
as a listener, i want top tracks and artists for a chosen time window with play counts, so that i
can see what i have been listening to.
- windows: 7 days, 4 weeks, 6 months, all time; 4 weeks is the default
- every row shows its play count

#### US-ANL-02 keep older plays in view
as a listener, i want music outside the chosen window to still appear below the in-window
results, so that a short window never looks empty.
- in-window results come first
- older results follow under an "earlier" divider, visually quieter

#### US-ANL-03 listening over time
as a listener, i want a chart of minutes listened per day in the chosen window, so that i can see
when i listen.

#### US-ANL-04 bring my history with me
as a listener, i want to import my spotify listening history export, so that stats and
recommendations do not start from zero.
- both the standard and the extended history formats import
- plays for files not in the library are kept and linked once the file shows up

### insights

#### US-INS-01 better automatic next tracks
as a listener, i want the automatic next track to be one i am likely to finish, so that i skip
less when the queue runs out.
- picks use my own play and skip history

#### US-INS-02 see why a track was picked
as a listener, i want a short reason next to an automatically picked track, so that the choice is
not a mystery.
- the reason is one line, e.g. "same era as your last three plays"

#### US-INS-03 no guessing on unfamiliar music
as a listener, i want resona to fall back to a simple rule when it knows too little about my
taste for a track, so that picks never feel random.
- when the model has too little data, the pick comes from the simple rule and the reason says so

#### US-INS-04 only switch on what works
as a listener, i want learned picks enabled only if they beat the simple rule on my own
history, so that the feature earns its place.
- learned picks are compared against the simple rule before they are enabled

## non-functional requirements

| id | requirement | measure |
|---|---|---|
| NFR-01 | local-first | every feature except the artist photo lookup works with no network |
| NFR-02 | network policy | only artist names, album titles, and musicbrainz ids leave the machine, and only after the lookup is turned on |
| NFR-03 | pick latency | choosing the next track takes under 50 ms on a 20,000 track library |
| NFR-04 | playback responsiveness | transport commands take effect within 100 ms; progress updates re-render only the progress bar and the player view |
| NFR-05 | memory | under 300 MB resident during playback with 20,000 tracks; the insights learner never runs during playback |
| NFR-06 | library scale | a 20,000 track library indexes fully; a launch with no file changes finishes reconciling in under 5 s |
| NFR-07 | change detection | file changes appear in the app within 5 s while it is open |
| NFR-08 | data safety | migrations never drop play history; missing files keep their history |
| NFR-09 | platform | macOS 14 or later on apple silicon for v2.0.0 |
| NFR-10 | accessibility | every control is reachable by keyboard and shows a visible focus state |
| NFR-11 | reproducible evaluation | insights results are reproducible from a fixed seed and the exported data |

## out of scope for v2.0.0

- streaming services, accounts, and cloud sync
- concept albums, related artists, genre pages, smart shuffle, and monthly mixes (planned for later 2.x releases)
- equalizer, crossfade, and gapless playback
- windows and linux builds, and signed or notarized builds
- social and sharing features
