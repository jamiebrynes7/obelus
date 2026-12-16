---
# obelus-1425
title: Trim the diff features you choose to drop
status: completed
type: task
priority: normal
created_at: 2026-12-16T22:35:48Z
updated_at: 2026-12-16T23:05:26Z
parent: obelus-zkkb
blocked_by:
    - obelus-yuiw
---

**Spec:** `docs/specs/2026-12-16-own-the-diff.md` — Copy first, then trim

## What to build

A smaller `obelus-diff`. Unused is not the same as unwanted, so the user chooses from the list below before anything is removed.

## Acceptance criteria

- [x] The list below is re-checked against the code, and the user's keep or drop choice for each group is recorded here
- [x] Every group marked drop is gone, along with its tests and strings
- [x] Every group marked keep still works and keeps its tests

## Constraints

- The UI scenarios render as before.

## Notes

Not used by obelus on 2026-12-16, from a name search of the component's public API:

| Group | What it does | Keep or drop |
| --- | --- | --- |
| Merge conflicts | Parses conflict markers, shows and resolves conflicts | drop |
| Reference views | Shows a whole unchanged file, or excerpts of one | keep |
| Soft wrap | Wraps long lines instead of scrolling sideways | drop |
| Change signs and bars | `+`/`−` signs or coloured bars beside changed lines (obelus shows neither) | drop |
| Next and previous change | Jumps between changed groups | keep |
| Top visible line | Reports the source line at the top of the view; may help obelus-2o5h | keep |
| Expand or collapse everything | All unchanged code, or all files, at once | drop |
| Built-in add-comment button | obelus draws its own in the gutter | drop |
| Line and text clicks, text hover, text cursor | Hooks for things like go-to-definition links | drop |
| Line decorations | Background marks such as diagnostics | drop |
| Underlined or recoloured text spans | Extra styling for highlighted spans | drop |
| Default header slots | Prefix, title suffix and suffix. The header-click bean needs the suffix slot | keep the suffix slot, drop the rest |
| Display options | Hide line numbers, headers, pinned header, syntax colours or change tint; hunk separator style; split ratio; scrollbar mode | drop |
| Custom syntax highlighter | Swaps in the app's own highlighter | keep |
| Tuning limits | Lines per expansion, shortest fold, inline comparison unit, length limits | drop |
| Replacing files in place | Swaps the files without rebuilding the view | drop |
| Patch details | Language override, git extended headers, binary flag, accepting cut-off patches | drop |
| Compatibility aliases | Second names for other options | drop |

The user chose on 2026-12-16. The aliases and header slots were not asked about: the aliases are second names only, and obelus-jvvt needs the suffix slot. A dropped setting is fixed at the value obelus uses now.

## Summary of Changes

Removed every group marked drop, with its tests and strings; the kept groups kept theirs. Fixed values: 20 lines per fold expansion, folds of at least 2 lines, word-level inline changes, 1000-byte limits for inline comparison and highlighting.

The extended headers and the binary flag are no longer public, but the notice for a file without text changes still shows them, as obelus does today.

All 84 UI scenarios render byte-identically to before the trim.
