---
# obelus-k8lt
title: As a reviewer, I want to decide a session
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-12-02T09:06:35Z
parent: obelus-255b
blocked_by:
    - obelus-p62k
    - obelus-pr7y
    - obelus-69nb
    - obelus-lfky
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (bottom bar), Data flow

## What to build

An overall comment field plus Approve, Request changes and Dismiss, for any session kind. The decision reaches whoever is waiting.

## Acceptance criteria

- [x] Each button sends the matching decision with the overall comment, and a concurrently running `obelus wait` prints it
- [x] The decided session leaves the pending list, and the Dock badge count drops with it (obelus-dopu)
- [x] Verified by committed tests that `nix flake check` runs: a gpui test with simulated clicks and a real CLI `wait` whose JSON is asserted

## Summary of Changes

- **protocol:** `SessionSummary` carries `decision: Option<Decision>`, left out of the JSON while the session is pending, plus `is_pending()`. The new `Event::Decided { session }` carries the decided summary. This is the full-decision shape chosen with the user. There is no protocol version bump because nothing has shipped. `get` returns the decision with the session.
- **obelusd:** the store builds every summary from `IndexedSession`, and `create` and `decide` return the summary they just indexed. `Queue::decide` publishes `Decided` under the store lock, so each subscriber sees a decision exactly once: in its snapshot or as an event.
- **app:** `SessionQueue` keeps every session and lists only the pending ones, so the sidebar, `PendingOrder` and the Dock badge all drop a decided session. `Link::decide` runs off the UI thread through a `call_off_thread` helper it shares with `fetch_session`.
- **app bottom bar** (`ui/decision_bar.rs`): an overall comment field, and Dismiss, Request changes and Approve. It shows only while a pending session is open. Each pending session keeps its own `DecisionDraft`, pruned when the session stops pending. A blank comment is sent as no comment. The buttons lock while sending and after the decision is recorded. A failed send shows "The decision was not recorded." with the reason, and can be sent again. After a decision, the next pending session opens, through the existing follow-out-of-pending behaviour.
- **Tests:**
  - gpui click tests in `obelus-app/tests/decide_session.rs`: the comment is sent and the next session opens; a blank comment is left out; a comment is kept per session; the daemon being down is reported and the send can be retried.
  - Link-level Dock badge test for decided events.
  - Protocol wire-shape tests and store/daemon tests.
  - An end-to-end test (`obelus/tests/cli/decide_in_app.rs`, with obelus-app as a dev-dependency) in which each button releases a running `obelus wait`, whose printed JSON is asserted exactly.
- New UI scenario `decision-with-comment`.
- Draft entities are created lazily in `render`. The review suggested moving that to the point a session finishes loading, but that would mean passing a `Window` through `open`, the queue observer and the async resolve, for no change in behaviour.
- Follow-up: obelus-fvfc (a decide reply lost after the decision was recorded).
