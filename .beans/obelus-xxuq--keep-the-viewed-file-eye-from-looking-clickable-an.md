---
# obelus-xxuq
title: Keep the viewed-file eye from looking clickable and overlapping the scrollbar
status: completed
type: bug
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T16:09:18Z
parent: obelus-255b
---

From the e2e pass. The eye in the 'viewed file' control looks clickable but is not, and it overlaps the vertical scrollbar, so clicking it scrolls the diff instead. Either make it a real control or make it read as a mark, and keep it clear of the scrollbar.

## Summary of Changes

The eye beside each diff file header's Reviewed tickbox is now a child of the Checkbox, so it is part of the control: clicking it ticks or unticks the file, and it shares the tickbox's Reviewed tooltip and focus ring. The control is centred on its row and gets an 8px trailing margin (HEADER_SUFFIX_TRAILING_MARGIN) which, with the header's own 12px padding, keeps it clear of the vertical scrollbar's 16px hit area. Two tests in crates/obelus-app/tests/reviewed_files.rs pin this: clicking the tickbox label ticks a file, and the label ends at least Scrollbar::width() left of the diff body's right edge. Both fail against the old layout.
