---
# obelus-07ln
title: As a reviewer, I want to comment on specific parts of a doc
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-12-05T10:33:18Z
parent: obelus-255b
blocked_by:
    - obelus-hysz
    - obelus-k8lt
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Session model (decision annotations), GUI: Obelus.app (annotate anchoring)

## What to build

Clicking a rendered block attaches an inline comment beneath it. Comments are editable and deletable until the decision is submitted.

## Acceptance criteria

- [x] Each annotation in the decision carries the original file path, the block's source line range and its verbatim quote
- [x] Edited and deleted comments are reflected in the submitted decision
- [x] Verified by committed tests that `nix flake check` runs: unit tests of block → source-range mapping over a fixture doc, and a gpui test that adds, edits and deletes comments then asserts the decision JSON

## Summary of Changes

Clicking a block of a pending annotate doc opens an inline comment beneath it, with the diff comments' Unsaved/Saved lifecycle (Save, Cancel, Edit, Remove). A horizontal rule takes none. Each saved comment reaches the decision as an `Anchor::File` annotation: the session's original path, the block's source line range and its verbatim source as the quote.

- `BlockAnchor` sits beside the diff's `LineAnchor` under a `DraftAnchor` enum, so `AnnotationDraft` and `DecisionDraft` serve both. `BlockAnchor::of_recorded` places recorded doc comments, matching file and lines.
- `SessionContent::Annotate` carries `AnnotatedDoc { path, doc }`. The shown doc owns a `ScrollHandle`, so choosing a verdict with an unsaved block comment scrolls back to it. `doc_rows` is the single definition of row order, shared by render and reveal.
- `AnnotationCard` was extracted from `diff.rs` into `annotation_card.rs` and is shared by the diff and the doc.
- UI, as accepted by the user: a hovered block takes a solid blue outline, a block with an unsaved comment a dashed one, and comments sit behind an indented blue rail. Doc comments show no path or line numbers.
- Tests: unit tests of block → file/lines/quote over `tests/fixtures/every-block.md`; gpui tests in `tests/comment_on_doc.rs` (add/edit/remove → decision JSON, placement, blank box moves, rule, link click, commenting outline, scroll back to an unsaved comment deep in a long doc). Done-view and scenario fixtures now record the filed path (`doc.md`).

Follow-ups: obelus-qq7c (keyboard and per-block labels), obelus-83we (rename LineAnchor to DiffAnchor).
