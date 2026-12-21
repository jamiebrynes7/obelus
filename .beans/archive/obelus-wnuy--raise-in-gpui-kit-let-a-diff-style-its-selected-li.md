---
# obelus-wnuy
title: 'Raise in gpui-kit: let a diff style its selected lines with a fill and a left edge'
status: scrapped
type: task
priority: normal
created_at: 2026-12-16T21:20:42Z
updated_at: 2026-12-16T22:35:49Z
parent: obelus-yzuw
blocked_by:
    - obelus-9bxh
---

Upstream half of obelus-29ft.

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

Landed through the gpui-kit fork (docs/gpui-kit-fork.md). Done once the change is on the integration branch and its upstream PR is open; obelus-dea0 tracks the release.

- [ ] Topic branch `diff/<topic>` from upstream `main`, with a test in upstream's suite
- [ ] Cherry-picked onto the integration branch; obelus's `Cargo.lock` moved to it
- [ ] Upstream PR opened (agreed with the user first)

## Reasons for Scrapping

obelus is taking its own copy of gpui-kit's Diff component (docs/specs/2026-12-16-own-the-diff.md), so this is no longer an upstream change. obelus-29ft makes it in `obelus-diff` and holds these notes.
