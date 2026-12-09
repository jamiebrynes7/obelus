---
# obelus-9bj8
title: Find why a new doc comment box takes no typing right after a block click in gpui tests
status: todo
type: bug
created_at: 2026-12-09T11:35:38Z
updated_at: 2026-12-09T11:35:38Z
---

Spawned by obelus-dgnl. Clicking a block calls annotate_spot, which focuses the new AnnotationDraft's text box, yet in the gpui integration tests (comment_on_doc.rs) a window.input straight after window.click on the block does not reach it: a scoped input reports no observed keyboard focus inside the card, and an unscoped one leaves the comment empty. This is also true on main before obelus-dgnl. Every test clicks into the box first, so nothing covers the spec's 'focuses its text box' on a block click. Find out whether focus is lost in the real app or only in the test harness (the click's mouse-up, focus registration of the textarea with .test_support().track_focus), fix it, and add a test that types straight after the click.
