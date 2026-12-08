---
# obelus-fkfa
title: Announce a reviewed file in the file tree to VoiceOver
status: todo
type: task
created_at: 2026-12-08T22:02:04Z
updated_at: 2026-12-08T22:02:04Z
parent: obelus-255b
---

Follow-up from obelus-r3lb's review.

The file tree's Reviewed tick (`reviewed_mark` in crates/obelus-app/src/ui/file_tree.rs) is an unroled div with `aria_label("Reviewed")` inside the tree row. obelus-r3lb found that gpui-pre only creates an accessibility node for an element with a role, so VoiceOver never hears that a file is reviewed. Tests only count the tick by id (tests/reviewed_files.rs `reviewed_marks`), which has the same blind spot.

obelus-r3lb folded a file's change into its `TreeItem` label ("main.rs, modified") when the items are built (`file_tree_items`, from `ReviewDiff::new` and the filter). Reviewed state changes at runtime, so following that pattern means passing `ReviewedFiles` into item building and rebuilding the tree's items on every tick and untick, keeping the selection, as `show_files_matching` does. The alternative is to label the row where it renders, which needs gpui-kit to let a tree row's accessible label differ from `TreeItem.label`.

## Acceptance
- [ ] A reviewed file's tree row is announced as reviewed, e.g. "main.rs, modified, reviewed", and stops being once unticked
