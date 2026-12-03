---
# obelus-oxam
title: Keep the diff readable when the file tree is wide and the window narrow
status: todo
type: bug
priority: low
created_at: 2026-12-03T10:06:35Z
updated_at: 2026-12-03T10:06:35Z
parent: obelus-255b
---

Spawned by obelus-vmg6's code review.

The file-tree column does not shrink (`flex_shrink_0`, up to 480px) and the diff beside it is `flex_1().min_w_0()`, so with a wide sidebar, a wide file tree and a narrow window the diff can be squeezed to nothing. The sidebar already gives way to the open session (`NARROWEST_OPEN_SESSION`); the file tree should give way to the diff in the same spirit.

## Todo
- [ ] Decide what gives way first (file tree width, or a minimum diff width)
- [ ] Test it with a narrowed window, as `a_narrowed_window_shrinks_a_wide_sidebar_before_the_open_session` does
