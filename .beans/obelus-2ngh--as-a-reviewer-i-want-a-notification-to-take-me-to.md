---
# obelus-2ngh
title: As a reviewer, I want a notification to take me to its session
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:58Z
updated_at: 2026-12-08T21:22:15Z
parent: obelus-255b
blocked_by:
    - obelus-0s34
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Notifications, GUI: Obelus.app (`obelus://` URL)

## What to build

Clicking a notification opens the app on that session via `obelus://session/<id>`.

## Acceptance criteria

- [x] Handling an `obelus://session/<id>` URL selects that session, launching the app if needed
- [x] Notifications carry the session's URL
- [x] Verified by committed tests that `nix flake check` runs: a gpui test of URL handling; scheme registration is covered by the bundle-layout check

## Summary of Changes

Folded into obelus-xz6e's branch at the user's request.

- `obelus_app::open_session_url` parses a `SessionUrl`, shows the queue window (reopening it if closed) and opens the session through `QueueWindow::open`, the same path a sidebar click takes. A URL naming no session is an error and shows nothing.
- `main.rs` forwards gpui's `on_open_urls` through an unbounded channel into `open_session_url`, so a URL that arrives at cold launch waits for the app to start.
- gpui tests in `tests/queue_window.rs`: a URL opens its session, reopens a closed window on it, and a non-session URL is refused without a window. Scheme registration stays covered by the bundle-layout check.
- Notifications carrying the URL, and the end-to-end click, landed with obelus-xz6e.
