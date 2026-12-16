---
# obelus-s9wv
title: Ticking a later file reviewed at a diff's top pins the first file's header
status: todo
type: bug
priority: normal
created_at: 2026-12-05T13:55:19Z
updated_at: 2026-12-16T22:35:48Z
blocked_by:
    - obelus-1425
---

Spawned by obelus-ax5l. gpui-kit 0.12's DiffState::set_files_collapsed re-anchors via rebuild_at_anchor, which resolves a header row at the viewport top to that file's first source line and scrolls there, pinning the header over the diff. obelus-ax5l worked around the fresh-diff and decided-diff paths by scrolling to the first file header, but ticking a later file's Reviewed box (QueueWindow::mark_file_reviewed -> ReviewDiff::set_files_collapsed) cannot reuse that: obelus cannot read the scroll position, and a reviewer partway down must not be thrown to the top.

The real fix is upstream: have rebuild_at_anchor keep a header-row top as set_mode already does. Raise it with longbridge/gpui-kit, then bump and drop obelus's scroll-to-top compensations (ReviewDiff::new, show_every_carried_line_from_the_top) if the release covers them.

## Todo
- [ ] Reproduce: at a diff's top, tick a later file reviewed and check the first header is not pinned
- [ ] Add a regression test that ticking a file partway down keeps the scroll position (so no fix reuses obelus-ax5l's scroll-to-top)
- [ ] Bump gpui-kit once released and remove the obelus compensations

## Now done in obelus-diff

obelus is taking its own copy of the Diff component (docs/specs/2026-12-16-own-the-diff.md), so this change is made there, not upstream. This replaces any step here about waiting for, bumping or raising it in gpui-kit.

Notes moved from obelus-a2jm:

gpui-kit 0.12's DiffState::set_files_collapsed re-anchors via rebuild_at_anchor, which resolves a header row at the viewport top to that file's first source line and scrolls there, pinning the header over the diff. Have rebuild_at_anchor keep a header-row top, as set_mode already does.
