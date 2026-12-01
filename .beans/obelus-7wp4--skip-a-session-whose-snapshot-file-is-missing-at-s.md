---
# obelus-7wp4
title: Skip a session whose snapshot file is missing at startup
status: todo
type: task
priority: normal
created_at: 2026-12-01T12:13:30Z
updated_at: 2026-12-01T12:15:07Z
parent: obelus-255b
blocked_by:
    - obelus-btp1
---

Follow-up from obelus-pnq4 ontological review. Store::open admits a session once session.json (and an optional decision.json) decode; the snapshot file (content.md / snapshot.patch) is only read later by get. Atomic directory creation makes this safe today, but a hand-edited directory with a missing snapshot would list and then fail get with a storage error instead of being skipped as corrupt at startup. Belongs with obelus-btp1's corrupt-directory handling.

- [ ] Treat a session directory without its snapshot file as corrupt at startup (logged, skipped, left on disk)
- [ ] Cover it with a store test
