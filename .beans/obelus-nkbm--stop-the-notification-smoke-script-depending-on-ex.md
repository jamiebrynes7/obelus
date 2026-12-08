---
# obelus-nkbm
title: Stop the notification smoke script depending on exact log wording
status: todo
type: task
created_at: 2026-12-08T21:14:13Z
updated_at: 2026-12-08T21:14:13Z
---

Spawned by obelus-xz6e's ontology review (pre-existing). `scripts/smoke/notifications.sh` asserts on obelusd's log text ("posted a notification session=… authorization=…", and with --click "opened a session url session=… url=…"). Rewording a log message silently breaks the smoke check, and nothing in `nix flake check` notices.

## Acceptance criteria

- [ ] The strings the smoke script waits for are pinned on the Rust side (shared constants or a test asserting the logged shape), so a rewording fails a flake check
