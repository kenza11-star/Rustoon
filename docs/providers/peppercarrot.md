# `peppercarrot`: Pepper&Carrot

Version 1, provider API 1, kind `OfficialApi`, category `Webcomic`.

## Provenance

The project's own documented API on `www.peppercarrot.com`:
<https://www.peppercarrot.com/en/documentation/130_API.html>. Work by David
Revoy. Pages are shown unchanged (low resolution variant).

## Permission

CC BY 4.0, attribution shown with every title:
<https://www.peppercarrot.com/en/license/index.html>

## Features

Search, details, chapters, pages, offline reading, health check. Languages en,
id, fr, es, de, ja, pt, each listed as its own title.

## Test evidence

All run in CI against the live site:

- `live_api_still_matches`: every page of episode 1 in en and id, every cover.
- `crates/core/tests/live_sources.rs`: the whole path through the core.
- `RealSourceFlowTest.aRealComicCanBeBrowsedAndRead`: Android emulator, catalog
  to rendered pages.

Offline fixtures: unit tests in `crates/providers/peppercarrot`.
