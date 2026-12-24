# Security and privacy review (2026-12-24)

A review of the code by its author, not an independent audit.

## Data

| Data | Where | Protection |
| --- | --- | --- |
| Library, history, bookmarks, settings | SQLite in app-private storage; browser local storage on web | Operating system sandbox only; not encrypted |
| Page cache and downloads | App-private files named by SHA-256 | Cache is size-bounded |
| Backup files | Wherever the user saves them | Not encrypted; the Android screen says so |

No accounts, analytics, crash reporting or advertising. Network requests go only
to content sources, with a `Rustoon/<version>` user agent; a source sees the
device's IP address and what is requested.

## Controls in place

- Sources declare allowed hosts; HTTPS only (plain HTTP only for loopback in
  tests); redirects are checked against the same list; sizes, timeouts, retries
  and request rate are bounded; non-image responses are refused.
- File names come from hashes, never from remote text.
- Android: only the `INTERNET` permission, `allowBackup="false"`.
- Web: a Content Security Policy without inline or third-party script; the page
  builds DOM nodes and never uses `innerHTML`.
- Restore validates the whole file first and cannot grant offline permission.

## Fixed during this review

- **RUSTSEC-2026-0459** (SQLite memory disclosure through a crafted database and
  WAL pair): `rusqlite` 0.40 to 0.41, bundling SQLite 3.54.1.

## Open items

- `cargo audit` still warns about unmaintained crates: `basic-toml` (build tool
  through UniFFI), and `paste`, `ttf-parser`, `zbus_names`, `zvariant`,
  `zvariant_derive` (through GPUI, desktop only).
- CI: actions are pinned by tag, not commit; jobs have `contents: write` to
  publish logs, and the lockfile step can push to `main`. Before accepting
  outside contributions: pin by commit, drop to read-only, remove both steps.
- No signed release builds; only debug builds are defined.
- No fuzzing of provider parsing, image decoding or backup parsing.
- Image decoding relies on each platform's decoder; very large dimensions are
  downsampled on Android and iOS but not limited on desktop.
- Nothing has been tested on a physical device.
