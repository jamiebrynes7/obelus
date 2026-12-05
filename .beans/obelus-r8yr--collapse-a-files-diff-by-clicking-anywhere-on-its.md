---
# obelus-r8yr
title: Collapse a file's diff by clicking anywhere on its header
status: todo
type: task
priority: normal
created_at: 2026-12-03T21:00:09Z
updated_at: 2026-12-05T15:24:22Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

Each file in a review diff has a filename header above its hunks. Clicking anywhere on that header, not just a small toggle, should collapse or expand that file's diff. The file headers and any existing fold toggle seem to come from gpui-kit's diff component rather than crates/obelus-app/src/ui/diff.rs. Check where the header's click target is set. If only gpui-kit can widen it, decide with the user whether to change it upstream or wrap it here.

Clicks on controls inside the header, such as the reviewed tickbox (obelus-ukbu), must not also toggle the collapse.

## Acceptance
- [ ] Clicking anywhere on a file header collapses that file's diff, and clicking again expands it
- [ ] Controls inside the header keep their own click and don't toggle the collapse
- [ ] The header reads as clickable (cursor, hover) and stays keyboard reachable
- [ ] A test covers collapsing and expanding from the header

## Feedback (e2e pass on 5191c77)

Clicking the filename in the file header should collapse/expand the file too; today it does not.
