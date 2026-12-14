---
# obelus-ax5l
title: A diff at its top jumps past its header when a later file collapses or the open session is decided
status: completed
type: bug
priority: normal
created_at: 2026-12-05T12:07:06Z
updated_at: 2026-12-05T13:58:12Z
---

Spawned by obelus-1t5e.

gpui-kit 0.12's DiffState re-anchors on every row-changing call (set_context_lines, set_files_collapsed, ...) via rebuild_at_anchor. When the viewport top is the first file's header, row_position resolves the header to that file's first source line, and reveal_line scrolls the list there: past the header, which is then pinned over the diff. set_mode guards against this ("a diff shown from its top stays there"); the other setters do not. obelus-1t5e avoided it for opening a decided session by building the diff with every carried line, but two paths remain:

- Reopening a pending session whose drafted reviewed files include a file other than the first: settle_fetch calls set_files_collapsed on the fresh diff before its first layout.
- Deciding the open session in the app while its diff is at its top: show_every_carried_line_once_decided calls set_context_lines(None).

Options: an upstream gpui-kit fix (keep a header-row top in rebuild_at_anchor, as set_mode does), or build/restore around it in obelus.

## Todo
- [ ] Reproduce both paths in tests that check the first file's header is not pinned
- [x] Fix (upstream or in obelus) so a diff at its top stays at its top

## Summary of Changes

Fixed in obelus. gpui-kit 0.12 is the latest release and exposes no scroll position, so obelus can't tell whether a diff is at its top. Instead it scrolls to the first file's header after the two re-anchoring calls. The user chose this trade-off.

- Reopening a pending session with reviewed files: `ParsedContent::show` / `ReviewDiff::new` now take the draft's `ReviewedFiles`. Construction collapses them and then scrolls to the first file's header, so a fresh diff always opens at its top. `ReviewDiff::set_files_collapsed` remains the only public collapse, used when a file is ticked.
- A shown session turning out decided: `ReviewDiff::show_every_carried_line_from_the_top` widens the context only when it is not already `None`, then scrolls to the first file's header. It runs on every render, and the guard keeps that from scrolling every frame. A reader partway down jumps to the top. The user accepted this.
- Tests: `tests/reviewed_files.rs` covers reopening with a later file reviewed. A `window.rs` unit test covers a diff fetched while pending that the queue already reports decided.

Follow-ups: obelus-s9wv (ticking a later file reviewed at the top still pins the header; the real fix is upstream in gpui-kit's rebuild_at_anchor) and obelus-tmyb (share the header-not-pinned test check and its fixture).
