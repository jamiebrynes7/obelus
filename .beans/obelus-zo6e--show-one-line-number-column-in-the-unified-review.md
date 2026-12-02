---
# obelus-zo6e
title: Show one line-number column in the unified review diff
status: todo
type: task
created_at: 2026-12-02T16:10:42Z
updated_at: 2026-12-02T16:10:42Z
---

Raised in the user code review of obelus-pnta.

The unified review diff shows two line-number columns (old and new). Now that the +/- change column is gone and colour marks what changed, see whether one column of line numbers is enough: for example the new-side number for context and added lines and the old-side number for removed lines. This could be a gpui-kit option or an upstream change.

## Todo
- [ ] Find out whether gpui-kit's Diff can show one line-number column in unified mode, or what an upstream change would need
- [ ] Show one column if it reads clearly, keeping comment anchoring on the right side
