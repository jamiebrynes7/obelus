---
# obelus-ax5l
title: A diff at its top jumps past its header when a later file collapses or the open session is decided
status: todo
type: bug
created_at: 2026-12-05T12:07:06Z
updated_at: 2026-12-05T12:07:06Z
---

Spawned by obelus-1t5e.

gpui-kit 0.12's DiffState re-anchors on every row-changing call (set_context_lines, set_files_collapsed, ...) via rebuild_at_anchor. When the viewport top is the first file's header, row_position resolves the header to that file's first source line, and reveal_line scrolls the list there: past the header, which is then pinned over the diff. set_mode guards against this ("a diff shown from its top stays there"); the other setters do not. obelus-1t5e avoided it for opening a decided session by building the diff with every carried line, but two paths remain:

- Reopening a pending session whose drafted reviewed files include a file other than the first: settle_fetch calls set_files_collapsed on the fresh diff before its first layout.
- Deciding the open session in the app while its diff is at its top: show_every_carried_line_once_decided calls set_context_lines(None).

Options: an upstream gpui-kit fix (keep a header-row top in rebuild_at_anchor, as set_mode does), or build/restore around it in obelus.

## Todo
- [ ] Reproduce both paths in tests that check the first file's header is not pinned
- [ ] Fix (upstream or in obelus) so a diff at its top stays at its top
