---
# obelus-29ft
title: Show lines picked in a diff with a light fill and a left edge
status: completed
type: task
priority: normal
created_at: 2026-12-04T21:42:13Z
updated_at: 2026-12-17T23:13:19Z
blocked_by:
    - obelus-idkd
---

Spawned by obelus-ph8c (user acceptance note on the diff-lines-commented-across-sides render).

A unified-view line selection that spans removed and added lines (obelus-ph8c) is drawn with gpui-kit's plain selection fill across every row and the gutter. It works, but reads as a heavy block of blue over the change colours. Make it more visually pleasing, e.g. keep the removed/added tint visible under the selection or mark the selection with a lighter fill or edge.

Render `diff-lines-commented-across-sides` before and after.

## Widened on 2026-12-16

Raised again by the user while scrapping obelus-88u7: every line selection in the review diff, on one side or across both, is a solid blue block. It should look more polished, like GitHub's.

Look chosen by the user: a translucent fill over the selected rows, with the red/green tint and word-level highlights showing through, plus a solid accent edge down the left of the selected rows. The colours come from the palette. obelus-wnuy adds the option this needs to gpui-kit.

- [x] Selected lines show the fill and left edge, in unified and split views, light and dark
- [x] The selection reads clearly without hiding which lines were removed or added, or their word-level highlights
- [x] It looks the same for a start-comment drag, a line-number drag and a keyboard selection
- [x] Before/after renders of `diff-lines-being-picked`, `diff-lines-selected-from-the-keyboard` and `diff-lines-commented-across-sides`, plus a split-view selection, in light and dark

## Now done in obelus-diff

obelus is taking its own copy of the Diff component (docs/specs/2026-12-16-own-the-diff.md), so this change is made there, not upstream. This replaces any step here about waiting for, bumping or raising it in gpui-kit.

Notes moved from obelus-wnuy:

The Diff component hardcodes how selected lines look (`code_line` and `line_highlights` in `crates/component/src/diff/mod.rs`; the same in 0.13.0, 1.0.0 and `main` on 2026-12-16):

- the row's `.bg(theme.selection)` replaces the added/removed tint instead of lying over it;
- `line_highlights` puts the same fill behind the text, hiding word-level changes, and a translucent colour would be applied twice there.

So making the theme's `selection` colour translucent does not fix it, and would change every text selection too. `DiffDecoration` does not help either: it is skipped on selected lines.

Proposed upstream change: an opt-in builder option on `Diff` giving selected lines a fill and a left edge colour. The default keeps today's look. When set:

- the fill is an overlay above the change tint, like a decoration's, and the fill behind the text is dropped, so the tint and word-level changes show through;
- a narrow solid edge runs down the left of each selected row, without shifting the gutters or code;
- in split view, the fill and edge stay in the selected side's column;
- dragging across text still shows the ordinary text selection.

The option's name and shape are open.

## Summary of Changes

Lines in the diff's line selection no longer replace the row's change tint with solid blue. obelus-diff's `SelectedLook` paints the palette's `selection` colour at alpha 0.2 over the row, plus a solid edge about 3px wide down the row's left, in that side's column in split view. `line_highlights` no longer puts the selection behind the text, so the red/green tint and word-level highlights show through, and selecting a line no longer re-lays out its text. A hovered line number on a selected row draws no grey cell (from the user's acceptance note). Selected lines are marked selected for VoiceOver. `row_fills` fixes the paint order and has tests. New UI scenario `split-diff-lines-selected`. Acceptance (ob-qwufpb) and code review (ob-mdooak) were approved. Follow-up obelus-r6tx gives line selection and text selection distinct names.
