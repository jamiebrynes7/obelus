---
# obelus-tmyb
title: Share the 'first file header is not pinned' test check and its long-file fixture
status: todo
type: task
priority: normal
created_at: 2026-12-05T13:55:19Z
updated_at: 2026-12-20T10:20:32Z
---

Spawned by obelus-ax5l. Three tests now decide whether a diff opened at its first file's header the same way (the header labelled 'Collapse <path>' sits inside the ('diff-file', 0) element and at or below 'diff-body''s top) and each builds its own 80-line src/long.rs patch: tests/done_view.rs (a_decided_diff_taller_than_its_viewport_opens_at_its_first_file_header), tests/reviewed_files.rs (shows_the_first_file_header_unpinned_at_the_top) and the window.rs unit test a_diff_returns_to_its_first_file_header_once_its_open_session_is_decided. All three lean on gpui-kit's internal element ids. Move the check and the fixture into crate::test_support (as 0d7ae51 did for the verdict menu).

## Todo
- [ ] Add the check and long-file patch to test_support
- [ ] Use them from all three tests


## Update (2026-12-20)

This is related to obelus-ai8q (shared obelus-app test support, epic obelus-04d3).
