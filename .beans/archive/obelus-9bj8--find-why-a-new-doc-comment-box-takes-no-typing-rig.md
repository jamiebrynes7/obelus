---
# obelus-9bj8
title: Find why a new doc comment box takes no typing right after a block click in gpui tests
status: completed
type: bug
priority: normal
created_at: 2026-12-09T11:35:38Z
updated_at: 2026-12-11T17:50:31Z
---

Spawned by obelus-dgnl. Clicking a block calls annotate_spot, which focuses the new AnnotationDraft's text box, yet in the gpui integration tests (comment_on_doc.rs) a window.input straight after window.click on the block does not reach it: a scoped input reports no observed keyboard focus inside the card, and an unscoped one leaves the comment empty. This is also true on main before obelus-dgnl. Every test clicks into the box first, so nothing covers the spec's 'focuses its text box' on a block click. Find out whether focus is lost in the real app or only in the test harness (the click's mouse-up, focus registration of the textarea with .test_support().track_focus), fix it, and add a test that types straight after the click.

## Summary of Changes

Focus is only lost in the test harness, not the real app. Pressing a doc block makes the doc's selectable text defer a focus onto its own handle (gpui-base `SelectableTextState::focus` → `window.defer`). The platform delivers each input event in its own `update`, so that deferred focus runs before mouse-up, and the click handler's focus on the new comment box wins. gpui-kit's `TestWindowExt::click` sends mouse-down and mouse-up in one update, so the deferred focus ran last and took focus from the box.

`click_block` in comment_on_doc.rs now sends pointer-down and pointer-up in separate updates, as the platform does, and asserts the block is visible. A new test, `a_click_on_a_block_takes_typing_into_its_new_comment_box`, types straight after the click and checks the comment reaches the decision. It fails with the old one-update click. No app code changed. Raising the batching upstream is obelus-4vxm.
