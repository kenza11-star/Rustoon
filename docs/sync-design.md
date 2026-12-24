# Accounts and cross-device sync: design

**Status: design only.** There is no server, account or network sync. The
conflict rules are implemented and tested in `crates/sync`; no app uses them.

## Principles

- Sync is optional. Reading works fully without an account.
- Only user data moves: library, progress, bookmarks, reader settings. Never
  page images, page addresses or provider credentials.
- Reading history is sensitive, so records are encrypted on the device.

## Records and conflicts

Each record carries the time of its last change. A removal is also a record (a
tombstone). For one record the winner is, in order:

1. the later change time;
2. on a tie, "present" over "removed", so nothing is lost by coincidence;
3. on a tie, the greater value (the further page).

This is a maximum, so merging is commutative, associative and idempotent
(property tests in `crates/sync`): devices can sync in any order and retry
freely.

| Situation | Result |
| --- | --- |
| Read page 15, later reread page 3 elsewhere | Page 3 (the latest choice) |
| Removed on one device, other device has not heard | Stays removed |
| Removed, then added again later | Present |
| Settings changed on two devices | The later set as a whole |
| A device clock runs far ahead | Receiver clamps times to its own "now" first |

Known weakness: clocks. Clamping limits a fast clock but a slow one loses
conflicts it should win. A server-issued version counter would fix that and is
the first thing to reconsider before building this.

## What an implementation still needs

1. Tombstones and change times in the database (removals are not recorded today).
2. An account service: sign-in by a standard protocol (OAuth 2.0 with PKCE),
   tokens kept in Android Keystore, iOS Keychain or the desktop secret store.
3. End-to-end encryption with a key the server never sees, and a recovery story.
4. A small API: push changed records, pull since a cursor; size and rate limits.
5. Tombstone expiry, with a full resync for devices older than the expiry.
6. Account deletion and data export.

## Backup and restore (implemented)

One JSON document (`"format": "rustoon-backup"`, version 1) with titles,
chapter lists, library, progress, bookmarks and settings.

- Restoring **merges and never deletes**: newer local progress is kept, an
  existing library entry keeps its date, bookmarks are combined, settings are
  replaced by the backup's.
- The whole file is validated before anything is written. Limit 16 MiB.
- Writes are not one transaction. Every step is repeatable, so after an
  interruption restore the same file again.
- A title new to this install arrives without offline permission until its
  source is asked again: a file cannot grant permissions.
- Not included: downloads, cached images, which sources are switched off.
- The file is **not encrypted**.
- Available on Android (system file picker) and web. Not on desktop or iOS.
