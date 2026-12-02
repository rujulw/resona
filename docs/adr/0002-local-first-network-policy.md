# 0002 local-first and opt-in network policy

- status: accepted
- date: 2026-12-02

## context
the library is the listener's own files and the play history is a record of their listening.
none of it needs a server to be useful (NFR-01). the one feature that does need the network is
artist photos and missing album covers (US-CAT-03), and NFR-02 limits what may be sent for it.

## decision
resona makes no network requests until the listener turns on the online lookup in settings.
once it is on, requests go only to the hosts below and carry only the fields listed for each.

| host | purpose | fields sent |
|---|---|---|
| musicbrainz.org | resolve artist and release ids | artist name, album title |
| wikidata.org, commons.wikimedia.org | artist photo | musicbrainz artist id, wikidata item id |
| coverartarchive.org | missing album cover | musicbrainz release id |

never sent: file paths, file contents or hashes, play history, playlists, account or contact
details. the user agent is `resona/<version>` with no contact information. settings shows this
table, the on and off switch, and the time of the last request.

## alternatives
- **lookup on by default with an opt-out.** gives photos on first launch, but sends the
  listener's library contents before they agreed to it.
- **a resona server that proxies lookups.** could cache results and hide the listener's ip from
  third parties, but it is a service to run and pay for, and every listener's library would pass
  through it.
- **no network at all.** the simplest policy, but artist pages would be mosaics forever.

## consequences
- every feature except photo lookup works offline, and tests can run with the network blocked.
- adding a host or a field means updating this adr first, so the settings table stays accurate.
- musicbrainz allows one request per second, so lookups run as a rate limited background queue
  and never block the ui.
