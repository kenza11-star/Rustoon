# `commons`: Wikimedia Commons (public domain)

Version 1, provider API 1, kind `PublicDomain`, category `ComicStrip`,
language en.

## Provenance

Scans hosted on Wikimedia Commons, read through the MediaWiki API:
<https://www.mediawiki.org/wiki/API:Imageinfo>. The works are a fixed list in
the code, not a search of Commons:

| Work | Files |
| --- | --- |
| Little Nemo in Slumberland (1905), Winsor McCay (1869–1934) | `Little Nemo 1905-10-15`, `-11-12`, `-11-26`, `-12-24`, `-12-31` |

Requests go to `commons.wikimedia.org` (API), `upload.wikimedia.org` and
`thumb.wikimedia.org` (pictures) only.

## Permission

Public domain. The app asks Commons for each file's `LicenseShortName` and
leaves out any file not marked "Public domain". Reuse guidance:
<https://commons.wikimedia.org/wiki/Commons:Reusing_content_outside_Wikimedia>.
The marking is Commons' statement, not legal advice; check the rules of your own
country before redistributing.

## Features

Search, details, chapters (by month), pages, offline reading, health check
(every listed file exists and is still marked public domain).

## Test evidence

All run in CI against the live site:

- `live_api_still_matches`: every listed page downloads as a picture.
- `crates/core/tests/live_sources.rs`: the whole path through the core.
- `RealSourceFlowTest.aPublicDomainStripCanBeRead`: Android emulator.

Offline fixtures: unit tests in `crates/providers/commons`, including refusal of
a file that is not public domain.
