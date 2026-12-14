---
# obelus-69nb
title: Restructure obelus-app into daemon, queue and ui modules
status: completed
type: task
priority: normal
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-30T15:13:07Z
parent: obelus-255b
blocked_by:
    - obelus-qqsc
---

Group obelus-app by concern so names stop carrying prefixes, and separate the session queue from connection state so selection and draft annotations survive a daemon reconnect.

## What to build

- `app.rs` (was queue_app): composition root — global, entities, windows, reopen.
- `config.rs`: app Config (home, reconnect interval) built in main; the log destination is the home's logs directory, as in obelusd.
- `daemon/link.rs`: subscription thread and `Link` entity with a `Connection` state (was DaemonLink / LinkState). The queue is no longer held inside the connection state.
- `queue/`: `SessionQueue` (was PendingSessions), gpui-free, holding every subscribed summary; pending groups derived from it.
- `ui/`: `window.rs` (was queue_window), `sidebar.rs`, `status.rs`. The only place that renders.
- An ast-grep rule that forbids gpui imports under `queue/` (and `content/` once it exists), with rule tests.

## Acceptance criteria

- [x] Module layout as above; no top-level file is named for a concern another module owns
- [x] A disconnect followed by a resubscribe keeps the SessionQueue entity (state replaced from the new snapshot, not the entity recreated)
- [x] ast-grep rule rejects `gpui_kit` use in `queue/`, covered by rule tests
- [x] Existing GUI tests pass unchanged in behaviour

## Summary of Changes

- obelus-app is now grouped by concern: `app.rs` (composition root, owns the `SessionQueue` and `Link` entities and the window), `config.rs` (`Config { home, reconnect_interval }`, mirroring obelusd; logs go to `home.logs()`), `daemon/link.rs` (`Link` + `Connection` state), `queue/` (gpui-free `SessionQueue` with `replace`/`record` and a single `pending()` seam feeding `pending_groups`/`has_pending`), and `ui/` (`window`, `sidebar`, `status`, `notice`).
- The queue is no longer inside the connection state: `Link` writes into the one `Entity<SessionQueue>` it is given, replacing its contents on each resubscribe. Unit tests pin that a resubscribe replaces the same entity's state and that events arriving while disconnected are dropped.
- `Status` was named `Connection` instead, to avoid a clash with the session pending/decided status (ontological review).
- New ast-grep rule `no-gpui-in-view-models` rejects gpui crates and `crate::ui|daemon|app` paths under `queue/` and `content/`, with rule tests.
- Follow-up: obelus-tdvq (settle what "queue" means across daemon, app and spec).
