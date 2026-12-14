---
# obelus-0axh
title: As a reviewer, I want to read a filed diff
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-30T23:58:50Z
parent: obelus-255b
blocked_by:
    - obelus-eifj
    - obelus-pr7y
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (review content pane), Error handling (unparseable patch)

## What to build

Selecting a review session shows a file-by-file unified diff with collapsible files and syntax highlighting.

## Acceptance criteria

- [x] Files in a fixture patch render separately and collapse/expand
- [x] A patch that doesn't parse shows as raw text with a banner, and the session can still be decided
- [x] Verified by committed tests that `nix flake check` runs: patch-parser unit tests (including malformed input) and a gpui test over fixture patches

## Summary of Changes

A review session now renders through gpui-kit's `Diff`/`DiffState`: one section per file, each collapsible, syntax-highlighted via the newly enabled gpui-kit `syntect` feature. `ui::shown_content::ShownContent` turns the gpui-free `SessionContent` into what the window shows (Markdown, Diff, EmptyPatch, UnparsedPatch); `OpenSession` became generic over that so content/ stays gpui-free (the ast-grep rule note now says so). A patch `DiffFile::parse` rejects is a normal shown session with the raw text under a parse-error banner (not the Unavailable state), so the decision bar from obelus-k8lt will apply to it; an empty patch shows a notice. Stale loads skip parsing.

Tests: `ShownContent` unit tests over fixture patches (two files, malformed, non-diff text, headerless hunk, truncated hunk, empty), and `tests/review_diff.rs` gpui tests that collapse/expand each file and open a malformed patch. The old raw-text review test in markdown_doc.rs was superseded.

Follow-ups: obelus-lz5c, obelus-y428, obelus-qsn5.
