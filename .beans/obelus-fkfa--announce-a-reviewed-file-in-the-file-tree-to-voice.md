---
# obelus-fkfa
title: Announce a reviewed file in the file tree to VoiceOver
status: completed
type: task
priority: normal
created_at: 2026-12-08T22:02:04Z
updated_at: 2026-12-16T11:55:26Z
parent: obelus-255b
---

Follow-up from obelus-r3lb's review.

The file tree's Reviewed tick (`reviewed_mark` in crates/obelus-app/src/ui/file_tree.rs) is an unroled div with `aria_label("Reviewed")` inside the tree row. obelus-r3lb found that gpui-pre only creates an accessibility node for an element with a role, so VoiceOver never hears that a file is reviewed. Tests only count the tick by id (tests/reviewed_files.rs `reviewed_marks`), which has the same blind spot.

obelus-r3lb folded a file's change into its `TreeItem` label ("main.rs, modified") when the items are built (`file_tree_items`, from `ReviewDiff::new` and the filter). Reviewed state changes at runtime, so following that pattern means passing `ReviewedFiles` into item building and rebuilding the tree's items on every tick and untick, keeping the selection, as `show_files_matching` does. The alternative is to label the row where it renders, which needs gpui-kit to let a tree row's accessible label differ from `TreeItem.label`.

## Acceptance
- [x] A reviewed file's tree row is announced as reviewed, e.g. "main.rs, modified, reviewed", and stops being once unticked

## Summary of Changes

A file's tree row label, which VoiceOver announces, now ends in ", reviewed" while the file is ticked in the open decision draft ("queue.rs, modified, reviewed"). The suffix goes away when the file is unticked or the review is decided.

- `file_tree_items` takes the reviewed set and appends ", reviewed" after the change, in `file_accessible_name`. It also takes the folders to keep collapsed.
- The new `FileTreeSource` (src/ui/file_tree_source.rs) owns the tree entity and its inputs: paths, changes, filter and reviewed. The filter field narrows it, and it rebuilds the items while keeping the selection. A filter rebuild still opens every folder. A reviewed rebuild keeps the folders the user collapsed.
- `QueueWindow::render` feeds `reviewed_files_of(open decision)` into the source. That is the same rule the tick and the progress use, so the labels agree with them. The items are rebuilt only when the set changed.
- Tests: unit tests for the labels and for folders kept collapsed, and integration tests that tick and untick, filter, and check a collapsed folder and the selection both survive a tick.

Follow-up: obelus-qge5 (collapse at open picks its reviewed set by a different rule than the ticks; this predates this change).
