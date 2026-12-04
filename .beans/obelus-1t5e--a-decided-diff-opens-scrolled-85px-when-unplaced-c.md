---
# obelus-1t5e
title: A decided diff opens scrolled 8.5px when unplaced comments shrink it
status: todo
type: bug
created_at: 2026-12-04T19:47:46Z
updated_at: 2026-12-04T19:47:46Z
---

Spawned by obelus-m442.

Repro: tests/done_view.rs `a_decided_diff_shows_its_annotations_inline_and_read_only`. The three unplaced comments shrink the diff viewport to 354px, so the diff overflows. It opens with the list scrolled about 8.5px: the inline `Collapse src/socket.rs` button sits at y=281, above the diff document's top at 285. gpui-kit 0.11 does the same, so this predates the bump. Under 0.12 the scroll also pins socket.rs's header over the clipped inline one, so the header is drawn twice. A diff that fits its viewport (the `decided-review-session-with-unshown-comments` scenario) is not scrolled.

## Todo
- [ ] Find what scrolls the list (initial layout before the unplaced panel appears? anchor restoration?)
- [ ] Open the decided diff at its top, covered by a test that checks the header is not pinned
