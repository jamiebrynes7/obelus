---
# obelus-7wp4
title: Skip a session whose snapshot file is missing at startup
status: completed
type: task
priority: normal
created_at: 2026-12-01T12:13:30Z
updated_at: 2026-12-02T13:41:06Z
parent: obelus-255b
blocked_by:
    - obelus-btp1
---

Follow-up from obelus-pnq4 ontological review. Store::open admits a session once session.json (and an optional decision.json) decode; the snapshot file (content.md / snapshot.patch) is only read later by get. Atomic directory creation makes this safe today, but a hand-edited directory with a missing snapshot would list and then fail get with a storage error instead of being skipped as corrupt at startup. Belongs with obelus-btp1's corrupt-directory handling.

- [x] Treat a session directory without its snapshot file as corrupt at startup (logged, skipped, left on disk)
- [x] Cover it with a store test

## Summary of Changes

Store::open now checks, after decoding session.json, that the session's snapshot file (content.md for annotate, snapshot.patch for review, resolved through snapshot_file_name) exists and is a regular file. If not, loading fails with the new CorruptSession::MissingSnapshot, so the session is logged, skipped and left on disk through the existing corrupt-session path instead of listing and then failing get. A store test covers a missing annotate snapshot, a missing review snapshot and a directory in place of the snapshot. The spec's startup line now names a missing snapshot alongside a parse failure. Follow-up: obelus-o8ql (unreadable or non-UTF-8 snapshots).
