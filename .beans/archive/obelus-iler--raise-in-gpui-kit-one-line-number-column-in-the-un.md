---
# obelus-iler
title: 'Raise in gpui-kit: one line-number column in the unified diff'
status: scrapped
type: task
priority: normal
created_at: 2026-12-11T16:57:51Z
updated_at: 2026-12-16T22:35:49Z
parent: obelus-yzuw
blocked_by:
    - obelus-kh84
---

Upstream half of obelus-zo6e.

In gpui-component 0.12.0 and 0.13.0 the unified diff always shows two line-number columns. `Diff::line_number(bool)` is the only line-number option. `render_unified_cell` (crates/component/src/diff/mod.rs) passes both gutters `[(Original, original), (Modified, modified)]` to every row unless the file is single-column (`is_single_column`: unchanged or conflicted). `code_width` counts `gutter_width * 2.` in unified mode.

Proposed upstream change: an opt-in builder option on `Diff` (for example `unified_line_numbers(DiffUnifiedLineNumbers::Single)`; the default keeps today's two columns). In single mode:
- a row shows one gutter, for its own side: the new number for context and added lines, the old number for removed lines;
- `code_width` counts one gutter;
- a context row still targets **both** sides for annotations, decorations and span highlights. `code_line` builds its `positions` from the gutters it shows, so it has to keep both sides there. Otherwise a comment anchored on the old side of a context line (from split view) loses its highlight in unified view.

Add upstream tests: the gutter count and row width in single mode, and that a decoration on a context line's original position still paints in single mode.

Landed through the gpui-kit fork (docs/gpui-kit-fork.md). Done once the change is on the integration branch and its upstream PR is open; obelus-dea0 tracks the release.

- [ ] Topic branch `diff/<topic>` from upstream `main`, with a test in upstream's suite
- [ ] Cherry-picked onto the integration branch; obelus's `Cargo.lock` moved to it
- [ ] Upstream PR opened (agreed with the user first)

## Reasons for Scrapping

obelus is taking its own copy of gpui-kit's Diff component (docs/specs/2026-12-16-own-the-diff.md), so this is no longer an upstream change. obelus-zo6e makes it in `obelus-diff` and holds these notes.
