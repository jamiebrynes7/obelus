---
# obelus-yuiw
title: Show review diffs with our own copy of the Diff component
status: todo
type: task
priority: normal
created_at: 2026-12-16T22:35:48Z
updated_at: 2026-12-16T22:35:57Z
parent: obelus-zkkb
---

**Spec:** `docs/specs/2026-12-16-own-the-diff.md` — A new crate, The fork stays

## What to build

Obelus shows every diff through a new `obelus-diff` crate, copied from gpui-kit 0.13.0, and looks and behaves exactly as before.

## Acceptance criteria

- [ ] obelus-app shows diffs through `obelus-diff`, and the UI scenarios render as before
- [ ] The component's own tests run in this workspace and pass
- [ ] The diff's keyboard shortcuts each act once, though gpui-kit still registers its own
- [ ] Importing gpui-kit's Diff anywhere in the workspace fails the ast-grep check, with rule tests for allowed and banned imports
- [ ] The crate carries the Apache-2.0 licence text, and its README credits gpui-kit, names the version copied and says the files were modified
- [ ] The fork doc says diff changes belong in `obelus-diff` and no longer points at the scrapped obelus-yzuw and obelus-dea0, and CLAUDE.md's layout section mentions the crate

## Constraints

- No behaviour change and no trimming: this is reviewed as a faithful copy.
- `[patch.crates-io]` stays.

## Notes

- The only crate-private gpui-kit item the non-test code uses is the `language_name` helper (checked on 0.13.0).
- gpui-kit's own diff key bindings use the key context `Diff`, so ours needs another name.
- The fork's component and base sources are identical to the 0.13.0 release.
