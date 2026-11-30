---
# obelus-69nb
title: Restructure obelus-app into daemon, queue and ui modules
status: todo
type: task
priority: normal
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-29T18:32:36Z
parent: obelus-255b
blocked_by:
    - obelus-qqsc
---

Group obelus-app by concern so names stop carrying prefixes, and separate the session queue from connection state so selection and draft annotations survive a daemon reconnect.

## What to build

- `app.rs` (was queue_app): composition root — global, entities, windows, reopen.
- `config.rs`: app Config (home, reconnect interval, log destination) built in main.
- `daemon/link.rs`: subscription thread and `Link` entity with a connection `Status` (was DaemonLink / LinkState). The queue is no longer held inside the connection state.
- `queue/`: `SessionQueue` (was PendingSessions), gpui-free, holding every subscribed summary; pending groups derived from it.
- `ui/`: `window.rs` (was queue_window), `sidebar.rs`, `status.rs`. The only place that renders.
- An ast-grep rule that forbids gpui imports under `queue/` (and `content/` once it exists), with rule tests.

## Acceptance criteria

- [ ] Module layout as above; no top-level file is named for a concern another module owns
- [ ] A disconnect followed by a resubscribe keeps the SessionQueue entity (state replaced from the new snapshot, not the entity recreated)
- [ ] ast-grep rule rejects `gpui_kit` use in `queue/`, covered by rule tests
- [ ] Existing GUI tests pass unchanged in behaviour
