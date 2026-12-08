---
# obelus-r3lb
title: Check VoiceOver reads a file tree row's change mark
status: completed
type: task
priority: normal
created_at: 2026-12-03T22:14:15Z
updated_at: 2026-12-08T22:02:10Z
parent: obelus-255b
---

Follow-up from obelus-iaad's code review.

The file tree's change mark (crates/obelus-app/src/ui/file_tree.rs, `file_change_mark`) is an unroled div with an `aria_label` ("Added", "Renamed from <old path>", ...) nested inside the tree row, whose own accessible label stays the file name. The tests find the mark by id and read its label, which proves the label exists in gpui-kit's test tree but not that VoiceOver announces it on the row.

Check with VoiceOver, or from gpui-kit's accessibility code, whether an unroled labelled child of a TreeItem is exposed. If it is not, fold the change into the row's label (e.g. "connect.rs, renamed from crates/cli/src/client.rs") and update the tests and scenarios that find rows by file name.

## Acceptance
- [x] VoiceOver announces each file row's change, or the row's label carries it

## Summary of Changes

VoiceOver never heard the change mark. gpui-pre only creates an accessibility node for an element with a role (gpui-pre-0.3.15 src/element.rs, the `a11y_role()` branch), and the mark was an unroled div. The tree row's accessible label is `TreeItem.label` (gpui-base-0.12.0 src/tree.rs:471).

- `FileChange::accessible_name_of(name)` builds a changed file's spoken label, e.g. "connect.rs, renamed from crates/cli/src/client.rs".
- `file_tree_items` takes `&FileChanges` and labels each file `TreeItem` with it; `FileFilterField` carries the changes, so a filtered tree keeps the labels.
- The row's visible text now comes from `item_name(id)`, which shares `path_components` with the folder split, so the screen still shows the bare name.
- The ring is decorative now: it lost its unexposed `aria_label`.
- Tests and ui-scenarios find rows by their spoken labels; the spec says how a file row is announced.

Follow-ups: obelus-l71v (the same issue in the table of contents) and obelus-fkfa (the Reviewed tick in the file tree).
