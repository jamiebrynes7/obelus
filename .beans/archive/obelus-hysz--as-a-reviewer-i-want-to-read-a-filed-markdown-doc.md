---
# obelus-hysz
title: As a reviewer, I want to read a filed markdown doc
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-30T23:30:19Z
parent: obelus-255b
blocked_by:
    - obelus-pr7y
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (annotate content pane)

## What to build

Selecting an annotate session renders its markdown in the content pane.

## Acceptance criteria

- [ ] Headings, paragraphs, lists, code blocks, tables and block quotes in a fixture doc render as distinct blocks
- [x] Verified by committed tests that `nix flake check` runs: a gpui test over a fixture doc

## Summary of Changes

Clicking a sidebar row now opens that session in the content pane. An annotate session renders its markdown as distinct blocks.

- `content/markdown.rs`: `MarkdownDoc` parses the snapshot with markdown-rs (`markdown` 1.0, already in the lock through gpui-kit; now a direct dependency) into the units the spec says comments anchor to: headings, paragraphs, list items, code blocks, tables, quotes (plus Rule/Other). Each `Block` has its 1-based inclusive source line range, its verbatim source (the future annotation `quote`), readable plain text, and the markdown it renders: its own source plus only the link reference definitions it uses.
- `content/open_session.rs`: `OpenSession` (Nothing / Loading / Showing / Unavailable) tracks the open session and drops stale fetch replies. `SessionContent` follows `Filing.subject`.
- `Link::fetch_session` gets one session on a fresh connection, on its own thread.
- `QueueWindow::open` fetches the session and parses it off the main thread. An Unavailable session is fetched again when the link reconnects.
- UI: `ui/content.rs` (the pane's states) and `ui/markdown.rs` (one element per block with an accessibility role; gpui-kit `TextView` draws the block). Sidebar rows are clickable and the open one is highlighted.
- Tests: unit tests for blocks, line ranges, byte slicing, list items, definitions and unclosed fences, and for `OpenSession`. gpui tests (`tests/markdown_doc.rs`) open a fixture doc and assert each block's role and painted text, check that switching sessions works and that nothing shows before a session is opened. A unit test covers retry-on-reconnect.

Rebased onto the review subject (3bc728e): until obelus-0axh renders diffs, opening a review session shows its patch as raw monospace text.

Follow-ups: obelus-pzsz (deep nesting crashes or hangs the parser), obelus-uj8e (typed unavailable reason), obelus-6mg3 (footnotes; whether Rule/Other blocks are anchorable; blocks obelus-07ln), obelus-q6w6 (open session leaving the queue).
