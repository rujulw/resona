# 0003 track identity by audio hash

- status: accepted
- date: 2026-12-03

## context
plays, skips, and playlist entries all point at a track. if a track's identity comes from its
file path, renaming or moving the file creates a new track and the old one loses its history
(US-LIB-03, NFR-08). retagging is just as common: fixing a title or adding album art rewrites
the tag block at the start or end of the file.

## decision
every track gets a ulid when it is first seen, and that id never changes. a file is matched to
an existing track by, in order:

1. its musicbrainz recording id, when the tags carry one
2. its audio hash: blake3 over the audio frames only, skipping id3v2, id3v1, ape, vorbis
   comment, and mp4 metadata blocks

file locations live in `track_files`, keyed by library root and relative path. a rename or
move updates that row and nothing else.

## collisions
- **two identical copies of one file:** same hash, so one track with two `track_files` rows.
  playback uses whichever copy is present.
- **a retag:** tag blocks are outside the hash, so the track is unchanged.
- **a re-encode or remaster:** different audio, so a new track, unless both files carry the
  same musicbrainz recording id.
- **a file that is renamed and re-encoded while the app is closed:** the old track is marked
  missing and the new file becomes a new track. its history stays on the old track. merging
  the two by hand is out of scope for v2.0.0.

## alternatives
- **path-derived ids.** stable only until the first rename.
- **hash of the whole file.** changes on every retag.
- **acoustic fingerprints (chromaprint).** survive re-encodes, but cost a decode of every file
  on scan and bring a native dependency, for a case the recording id already covers when tags
  are good.

## consequences
- the first scan reads every file's audio once to hash it, so it is slower than a stat-only
  scan. later launches only rehash files whose size or mtime changed.
- each container needs its own logic to find where the audio starts and ends; the hasher is
  tested per format with retagged fixtures.
