---
# obelus-xn4i
title: Store sessions as obelusd-owned records with a format version
status: completed
type: task
priority: normal
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-30T09:36:27Z
parent: obelus-255b
blocked_by:
    - obelus-asbj
---

The store currently serialises protocol types (`SessionMetadata`) straight to `session.json`, coupling the on-disk format to the wire format. Pending sessions are never pruned, so a wire change would silently orphan them.

## What to build

- `store/` module: `mod.rs` (Store), `records.rs` (on-disk structs with explicit serde shape and a format version), `staged_directory.rs`.
- Conversions between records and protocol types live in the store.

## Acceptance criteria

- [x] `session.json` carries a format version; decoding a record with a version it does not know fails with a typed error (logging and skipping it at startup belongs to obelus-pnq4 / obelus-btp1, which add loading)
- [x] A golden test pins the exact on-disk JSON of a session record
- [x] No protocol type is serialised directly to disk

## Summary of Changes

- `crates/obelusd/src/store/` now holds `mod.rs` (Store), `records.rs` and `staged_directory.rs`.
- `session.json` is written from an obelusd-owned `SessionRecord` (nested `subject`, explicit `format_version: 1`), never from `SessionMetadata`. The conversions both ways live in `records.rs` and validate through `SessionId`/`Title`.
- Decoding is two steps. `SessionRecord::try_from(&[u8])` reads the version before the rest of the shape, so an unknown version fails with `UnreadableSessionRecord::UnknownFormatVersion` even if the rest no longer parses. `SessionMetadata::try_from(SessionRecord)` then validates id and title (`InvalidSessionRecord`), for callers that need a protocol type. Logging and skipping at startup is left to obelus-pnq4 / obelus-btp1, which add loading. Records written before this change have no version and decode as `Malformed`.
- `format_version` versions `session.json` only; a later on-disk file such as `decision.json` gets its own record type and version.
- A golden test pins the exact pretty JSON, including a nanosecond timestamp. The CLI annotate test reads the stored record through `TestDaemon::stored_session_metadata` instead of knowing the disk format.
