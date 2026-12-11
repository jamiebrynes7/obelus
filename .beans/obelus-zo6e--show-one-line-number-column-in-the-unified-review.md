---
# obelus-zo6e
title: Show one line-number column in the unified review diff
status: todo
type: task
priority: normal
created_at: 2026-12-02T16:10:42Z
updated_at: 2026-12-11T16:58:20Z
parent: obelus-yzuw
blocked_by:
    - obelus-9dnd
    - obelus-iler
---

Raised in the user code review of obelus-pnta.

The unified review diff shows two line-number columns (old and new). Now that the +/- change column is gone and colour marks what changed, show one column: the new-side number for context and added lines, the old-side number for removed lines.

gpui-kit 0.12 and 0.13 can't do this; obelus-iler adds the option upstream, and obelus picks it up from the fork's integration branch (docs/gpui-kit-fork.md).

## Consequences in obelus
- Clicking a context line's number in unified view anchors on the new side. Old-side anchoring of a context line stays possible from split view, and such a comment must still show its highlight in unified view (obelus-iler keeps both-side targeting for context rows).
- `crates/obelus-app/tests/comment_on_diff.rs` uses the first context line's **old** gutter (`first_old_line` → `context_line(1, 1)`) to tell that unified mode is showing. Move that to the new gutter.
- A drag from a removed line onto a context line becomes mixed-side; the selection code already handles that (`with_end_side`). Check it still reads well.

## Todo
- [ ] Turn on the single-column option in `ReviewDiff` (crates/obelus-app/src/ui/diff.rs)
- [ ] Update `comment_on_diff.rs` for the single gutter
- [ ] Before/after UI scenario evidence of the unified diff, accepted by the user
