---
# obelus-zo6e
title: Show one line-number column in the unified review diff
status: todo
type: task
priority: normal
created_at: 2026-12-02T16:10:42Z
updated_at: 2026-12-16T22:35:49Z
blocked_by:
    - obelus-9dnd
    - obelus-idkd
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

## Now done in obelus-diff

obelus is taking its own copy of the Diff component (docs/specs/2026-12-16-own-the-diff.md), so this change is made there, not upstream. This replaces any step here about waiting for, bumping or raising it in gpui-kit.

Notes moved from obelus-iler:

In gpui-component 0.12.0 and 0.13.0 the unified diff always shows two line-number columns. `Diff::line_number(bool)` is the only line-number option. `render_unified_cell` (crates/component/src/diff/mod.rs) passes both gutters `[(Original, original), (Modified, modified)]` to every row unless the file is single-column (`is_single_column`: unchanged or conflicted). `code_width` counts `gutter_width * 2.` in unified mode.

Proposed upstream change: an opt-in builder option on `Diff` (for example `unified_line_numbers(DiffUnifiedLineNumbers::Single)`; the default keeps today's two columns). In single mode:
- a row shows one gutter, for its own side: the new number for context and added lines, the old number for removed lines;
- `code_width` counts one gutter;
- a context row still targets **both** sides for annotations, decorations and span highlights. `code_line` builds its `positions` from the gutters it shows, so it has to keep both sides there. Otherwise a comment anchored on the old side of a context line (from split view) loses its highlight in unified view.

Add upstream tests: the gutter count and row width in single mode, and that a decoration on a context line's original position still paints in single mode.
