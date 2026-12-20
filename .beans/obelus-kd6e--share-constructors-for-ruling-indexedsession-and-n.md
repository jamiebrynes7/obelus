---
# obelus-kd6e
title: Share constructors for Ruling, IndexedSession and NewSession, and one test client helper
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:43Z
updated_at: 2026-12-20T10:20:13Z
parent: obelus-04d3
---

Audit Part 1 §1a and §5, Part 3 step 1. Shared constructors for the protocol and daemon types, so tests and production stop writing struct literals by hand.

## Scope

- **Ruling constructors in obelus-protocol:** `Ruling::approved()` / `Ruling::dismissed()`, or `From<Verdict> for Ruling`. They replace `approval()` (`crates/obelus-app/src/daemon/link.rs:383`) and the roughly 15 hand-written `Ruling { verdict, comment: None, annotations: Vec::new() }` literals. Examples: `ui/window.rs:2203/2304/2347`, `tests/decide_session.rs`, `tests/done_view.rs`, `tests/find.rs:44`, `obelusd/src/store/mod.rs:957`, `obelus-protocol/src/decision.rs:651`.
- **`IndexedSession::undecided(..)`** for the two `decision: None` literals in `obelusd/src/store/mod.rs:292/441`.
- **`NewSession` constructors that take a snapshot,** next to `review_session` / `annotate_session` in `obelus_protocol::test_support`. They replace the 19 literals behind 14 `file` / `file_doc` / `file_patch` / `file_session` helpers in obelus-app tests.
- **One way for a test to connect a client:** `TestDaemon::client()` or `Client::connect_to(socket)`. It replaces 45 `Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))` calls and the six wrappers on top of them: `fn client` in 5 app test files, `fn connect` in client tests, and the CLI's `TestDaemonExt`.
- **Test helpers that copy production logic:**
  - `queued_ids` (`daemon/link.rs:257`) should use `PendingOrder::of`.
  - protocol `test_support::summary()` should use `DiffStat::of_snapshot`.
  - The session fixtures copied across `link.rs:249`, `dock/mod.rs:44` and `queue/mod.rs:144` become one shared fixture.
- **Not in scope:** moving `ScriptedDaemon` to `obelus_protocol::test_support`. obelus-m9dp (completed) decided to keep it in `obelusd::test_support`, because its users import `TestDaemon` alongside it and the move would drop no dependency edge. Reopen that decision only if the user asks.

## Acceptance criteria

- [ ] `Ruling` has named constructors (or `From<Verdict>`), `approval()` is gone, and no `Ruling { .., comment: None, annotations: Vec::new() }` literal remains outside the constructor.
- [ ] `IndexedSession::undecided` exists and is used by both store sites.
- [ ] obelus-app tests build `NewSession` through the shared constructors; the per-file `file*` helpers are gone.
- [ ] Every test connects through the single client helper; the six wrappers are gone.
- [ ] `queued_ids`, `summary()` and the copied session fixtures reuse production logic or one shared fixture.
- [ ] Validation passes: fmt, clippy, tests and the ast-grep scan.


## Related beans

obelus-m9dp (completed) decided ScriptedDaemon stays in obelusd.
