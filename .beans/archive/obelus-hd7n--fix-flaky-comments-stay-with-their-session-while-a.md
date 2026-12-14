---
# obelus-hd7n
title: Fix flaky comments_stay_with_their_session_while_another_is_open
status: completed
type: bug
priority: normal
created_at: 2026-12-02T14:30:49Z
updated_at: 2026-12-02T14:41:57Z
parent: obelus-255b
---

Seen in CI on PR #56 (obelus-xeik, which touches only the binaries' logging). `crates/obelus-app/tests/comment_on_diff.rs` waits with `window.try_find_by_label("Socket errors")`. That lookup panics in gpui-kit (`test/query.rs:44`) with `ambiguous accessible label "Socket errors"`, because once the session is open the label matches both the sidebar row (`ob-…`) and the `session-header` > `session-title`. It passed 15/15 locally, so it depends on timing.

- [x] The test's label lookups are scoped (e.g. to the sidebar) or keyed by element id, so an open session's header cannot make them ambiguous

## Summary of Changes

The decided wait looked up "Socket errors" across the whole window while the session was still open, so it matched the sidebar row and the session header's title as well. gpui-kit panics on an ambiguous label, and whether it did depended on timing. comment_on_diff.rs now uses an `is_listed` helper that checks the sidebar's ListItem rows (the same evidence decide_session.rs and done_view.rs use), so the header can no longer match.
