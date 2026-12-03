# resona

[![ci](https://github.com/rujulw/resona/actions/workflows/ci.yml/badge.svg?branch=development)](https://github.com/rujulw/resona/actions/workflows/ci.yml)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![platform: macOS 14+](https://img.shields.io/badge/platform-macOS%2014%2B-lightgrey)

a local-first music player for private libraries. tauri, rust, react, sqlite.

v2 is in early development. there is nothing to run yet.

## goals

- play large local libraries with native audio and no cloud dependency
- keep the library in sync with the folders on disk, with no scan button
- search that ignores accents, case, and small typos
- learn next-track picks from listening history with a small model that can explain itself

## why v2

v1 shipped earlier in 2026 with local playback, playlists, a turntable player, and listening
stats. daily use showed the limits of its foundation. track identity was tied to file paths, so
renaming a file lost its history. the library only updated on a manual scan. all app state lived
in one place, so every playback tick re-rendered every view. artist images had to be dropped into
folders by hand.

v2 rebuilds that foundation and ports the parts of v1 that held up.

## status

requirements are in [docs/requirements/srs.md](docs/requirements/srs.md). progress is tracked in
[milestones](https://github.com/rujulw/resona/milestones).

## license

[MIT](LICENSE)
