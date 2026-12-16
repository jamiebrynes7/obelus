---
# obelus-1425
title: Trim the diff features you choose to drop
status: todo
type: task
priority: normal
created_at: 2026-12-16T22:35:48Z
updated_at: 2026-12-16T22:35:48Z
parent: obelus-zkkb
blocked_by:
    - obelus-yuiw
---

**Spec:** `docs/specs/2026-12-16-own-the-diff.md` — Copy first, then trim

## What to build

A smaller `obelus-diff`. Unused is not the same as unwanted, so the user chooses from the list below before anything is removed.

## Acceptance criteria

- [ ] The list below is re-checked against the code, and the user's keep or drop choice for each group is recorded here
- [ ] Every group marked drop is gone, along with its tests and strings
- [ ] Every group marked keep still works and keeps its tests

## Constraints

- The UI scenarios render as before.

## Notes

Not used by obelus on 2026-12-16, from a name search of the component's public API:

| Group | What it does | Keep or drop |
| --- | --- | --- |
| Merge conflicts | Parses conflict markers, shows and resolves conflicts | |
| Reference views | Shows a whole unchanged file, or excerpts of one | |
| Soft wrap | Wraps long lines instead of scrolling sideways | |
| Change signs and bars | `+`/`−` signs or coloured bars beside changed lines (obelus shows neither) | |
| Next and previous change | Jumps between changed groups | |
| Top visible line | Reports the source line at the top of the view; may help obelus-2o5h | |
| Expand or collapse everything | All unchanged code, or all files, at once | |
| Built-in add-comment button | obelus draws its own in the gutter | |
| Line and text clicks, text hover, text cursor | Hooks for things like go-to-definition links | |
| Line decorations | Background marks such as diagnostics | |
| Underlined or recoloured text spans | Extra styling for highlighted spans | |
| Default header slots | Prefix, title suffix and suffix. The header-click bean needs the suffix slot | |
| Display options | Hide line numbers, headers, pinned header, syntax colours or change tint; hunk separator style; split ratio; scrollbar mode | |
| Custom syntax highlighter | Swaps in the app's own highlighter | |
| Tuning limits | Lines per expansion, shortest fold, inline comparison unit, length limits | |
| Replacing files in place | Swaps the files without rebuilding the view | |
| Patch details | Language override, git extended headers, binary flag, accepting cut-off patches | |
| Compatibility aliases | Second names for other options | |
