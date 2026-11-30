---
# obelus-xn4i
title: Store sessions as obelusd-owned records with a format version
status: todo
type: task
priority: normal
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-29T18:32:36Z
parent: obelus-255b
blocked_by:
    - obelus-asbj
---

The store currently serialises protocol types (`SessionMetadata`) straight to `session.json`, coupling the on-disk format to the wire format. Pending sessions are never pruned, so a wire change would silently orphan them.

## What to build

- `store/` module: `mod.rs` (Store), `records.rs` (on-disk structs with explicit serde shape and a format version), `staged_directory.rs`.
- Conversions between records and protocol types live in the store.

## Acceptance criteria

- [ ] `session.json` carries a format version; the store rejects (logs and skips) a version it does not know
- [ ] A golden test pins the exact on-disk JSON of a session record
- [ ] No protocol type is serialised directly to disk
