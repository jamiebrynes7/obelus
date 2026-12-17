---
# obelus-jvvt
title: Toggle a file's collapse from its whole header inside obelus-diff
status: completed
type: task
priority: normal
created_at: 2026-12-16T22:35:49Z
updated_at: 2026-12-17T23:39:42Z
blocked_by:
    - obelus-1425
---

Replaces obelus-r3y2, which would have made this change upstream. obelus-r8yr already made the whole header clickable by copying the header into obelus-app; once the component does it itself, that copy can go.

In gpui-component 0.12.0, `file_header_bar` in crates/component/src/diff/mod.rs gives only the `collapse-file` chevron Button an on_click; the rest of the header row (path, line counts, status, header suffix) does nothing on click. `DiffState::toggle_file_collapsed` is pub(crate), so an app cannot widen the target without replacing the header content. obelus-r8yr does that with `Diff::render_header` (crates/obelus-app/src/ui/file_header.rs), which copies the default header layout: the path or `old → new`, the +/− counts, the status labels, and the suffix slot.

Proposed upstream change: make the header row itself toggle the collapse on click, with a pointer cursor. Include the row's own padding (`pl_1 pr_3 py_1`) and the gap after the chevron in the target. obelus covers them with negative margins. Hover styling was declined in obelus-r8yr. Slot content (prefix, title suffix, suffix) must keep its own clicks, for example by stopping propagation in the slots or by letting the row skip clicks a child handled. Add an upstream test showing that a click on the path collapses and expands the file, and that a click on a header-suffix control does not.

The upstream row must call `toggle_file_collapsed`, not `set_file_collapsed`. `toggle_file_collapsed` is pub(crate), so today obelus's row calls the public `set_file_collapsed`, which skips `show_collapsed_header` and does not emit `DiffEvent::FileCollapsed`/`FileExpanded`. A test in crates/obelus-app/tests/reviewed_files.rs shows the pinned-header case still lands on the collapsed header. Nothing in obelus listens for the collapse events yet.

Until the copy is gone, re-diff obelus's `file_header.rs` against gpui's `file_header_bar` on every gpui-kit bump. Check the `old → new` name, `is_single_column` for the line counts, and the `Diff.*File` status labels, which obelus hard-codes in English.

Once it is on the integration branch, replace obelus's `file_header` with `render_header_suffix` for the reviewed tickbox.


- [x] A click on the header row toggles the file, and a click on a suffix control does not, with a test in `obelus-diff`
- [x] Drop crates/obelus-app/src/ui/file_header.rs

## Note from obelus-zo6e

`crates/obelus-app/src/ui/file_header.rs` keeps a private copy of `is_single_column` (obelus-diff's is `DiffFile::is_single_column` in `document.rs`) and of the file-status labels (`lib.rs`, file header). Removing the header copy here should take both duplicates with it; check nothing in obelus-app still needs them.

## Summary of Changes

obelus-diff's file header row toggles collapse on a click anywhere, through `DiffState::toggle_file_collapsed`, so a click now scrolls the header into view and emits the collapse events. The chevron toggles once and the suffix slot keeps its own clicks. obelus-app's copied header (`file_header.rs`), along with its duplicate `is_single_column` and status labels, is gone; the Reviewed tickbox goes through `render_header_suffix`. `render_header`/`HeaderSlots` are removed. The header looks the same (renders byte-identical): obelus-diff now colours its counts through the new `change_color` and writes them with `append_line_counts`, both shared with obelus-app. The code review found that a press on the pinned header reached the line beneath it; the pinned header now blocks mouse presses but still scrolls. Code review approved (ob-h679ow). Follow-ups: obelus-zhdv, obelus-mnjp.
