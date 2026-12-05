---
# obelus-r8yr
title: Collapse a file's diff by clicking anywhere on its header
status: completed
type: task
priority: normal
created_at: 2026-12-03T21:00:09Z
updated_at: 2026-12-05T16:33:54Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

Each file in a review diff has a filename header above its hunks. Clicking anywhere on that header, not just a small toggle, should collapse or expand that file's diff. The file headers and any existing fold toggle seem to come from gpui-kit's diff component rather than crates/obelus-app/src/ui/diff.rs. Check where the header's click target is set. If only gpui-kit can widen it, decide with the user whether to change it upstream or wrap it here.

Clicks on controls inside the header, such as the reviewed tickbox (obelus-ukbu), must not also toggle the collapse.

## Acceptance
- [x] Clicking anywhere on a file header collapses that file's diff, and clicking again expands it
- [x] Controls inside the header keep their own click and don't toggle the collapse
- [x] The header reads as clickable (pointer cursor; the user dropped hover styling at acceptance) and stays keyboard reachable
- [x] A test covers collapsing and expanding from the header

## Feedback (e2e pass on 5191c77)

Clicking the filename in the file header should collapse/expand the file too; today it does not.

## Summary of Changes

gpui-kit 0.12 toggles a file only from its chevron, and `DiffState::toggle_file_collapsed` is pub(crate). With the user, we chose to wrap it here and also raise the change upstream (obelus-r3y2). obelus now replaces the header content through `Diff::render_header` with its own row (`ui/file_header.rs`). The row copies gpui-kit's default layout (`old → new` name, +/− counts, status label) and toggles the file through `DiffState::set_file_collapsed` on click. Negative margins stretch it over the bar's padding and the gap after the chevron, so the whole bar beside the chevron is the target. The reviewed tickbox sits in a header suffix that stops click propagation. `ReviewDiff::view` takes the optional suffix, so pending, drafted and decided diffs all get the clickable header. The row shows a pointer cursor and no hover styling, which the user declined at acceptance. The chevron stays as the keyboard path.

Tests: clicking the header name collapses and its far edge expands; the target spans the bar beside the chevron; clicking a pinned header's name lands on the collapsed header. The existing tickbox tests fail if the suffix's propagation stop is removed.
