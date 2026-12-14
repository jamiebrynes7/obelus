---
# obelus-fj3v
title: Test that a blocked verdict scrolls an off-screen unsaved comment into view
status: completed
type: task
priority: normal
created_at: 2026-12-02T19:53:36Z
updated_at: 2026-12-08T22:06:20Z
parent: obelus-255b
---

Deferred from obelus-kmox code review. reveal_annotation calls DiffState::scroll_to_line on the anchor's last line, but the socket.patch fixture fits on screen so no test fails if the scroll is removed. Also check the card below the line actually ends up visible, and decide whether the revealed comment should be the first in diff order rather than creation order.

## Decision

Reveal order stays creation order (user decision): each blocked verdict lands on a real unsaved comment, and saving it moves the next blocked verdict on to the next one.

## Summary of Changes

Added choosing_a_verdict_with_an_unsaved_comment_scrolled_away_scrolls_back_to_it to crates/obelus-app/tests/comment_on_diff.rs. It comments on line 40 of an 80-line added file, scrolls the comment away to the top of the diff, chooses a verdict, and waits until the whole card (Unsaved badge through Save button) sits inside diff-body below any pinned file header. The test fails both when reveal_annotation's scroll_to_line is removed and when it is swapped for scroll_to_file, so it pins scrolling to the comment, not just scrolling.

Supporting changes: open_review split out of start_reviewing_patch for patches too long to count rows; is_shown, row_id, scroll_diff and whole_comment_in_view helpers; the 80-line src/long.rs patch moved to fixtures/long-file.patch and shared by comment_on_diff, done_view and reviewed_files. Reveal order stays creation order (user decision). Follow-up: obelus-dfyu.
