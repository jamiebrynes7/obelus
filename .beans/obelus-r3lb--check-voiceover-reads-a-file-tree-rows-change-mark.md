---
# obelus-r3lb
title: Check VoiceOver reads a file tree row's change mark
status: todo
type: task
created_at: 2026-12-03T22:14:15Z
updated_at: 2026-12-03T22:14:15Z
parent: obelus-255b
---

Follow-up from obelus-iaad's code review.

The file tree's change mark (crates/obelus-app/src/ui/file_tree.rs, `file_change_mark`) is an unroled div with an `aria_label` ("Added", "Renamed from <old path>", ...) nested inside the tree row, whose own accessible label stays the file name. The tests find the mark by id and read its label, which proves the label exists in gpui-kit's test tree but not that VoiceOver announces it on the row.

Check with VoiceOver, or from gpui-kit's accessibility code, whether an unroled labelled child of a TreeItem is exposed. If it is not, fold the change into the row's label (e.g. "connect.rs, renamed from crates/cli/src/client.rs") and update the tests and scenarios that find rows by file name.

## Acceptance
- [ ] VoiceOver announces each file row's change, or the row's label carries it
