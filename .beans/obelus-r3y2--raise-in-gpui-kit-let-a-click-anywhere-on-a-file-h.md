---
# obelus-r3y2
title: 'Raise in gpui-kit: let a click anywhere on a file header toggle its collapse'
status: scrapped
type: task
priority: normal
created_at: 2026-12-05T16:26:27Z
updated_at: 2026-12-16T22:35:49Z
parent: obelus-yzuw
blocked_by:
    - obelus-kh84
---

Upstream half of obelus-r8yr.

In gpui-component 0.12.0, `file_header_bar` in crates/component/src/diff/mod.rs gives only the `collapse-file` chevron Button an on_click; the rest of the header row (path, line counts, status, header suffix) does nothing on click. `DiffState::toggle_file_collapsed` is pub(crate), so an app cannot widen the target without replacing the header content. obelus-r8yr does that with `Diff::render_header` (crates/obelus-app/src/ui/file_header.rs), which copies the default header layout: the path or `old → new`, the +/− counts, the status labels, and the suffix slot.

Proposed upstream change: make the header row itself toggle the collapse on click, with a pointer cursor. Include the row's own padding (`pl_1 pr_3 py_1`) and the gap after the chevron in the target. obelus covers them with negative margins. Hover styling was declined in obelus-r8yr. Slot content (prefix, title suffix, suffix) must keep its own clicks, for example by stopping propagation in the slots or by letting the row skip clicks a child handled. Add an upstream test showing that a click on the path collapses and expands the file, and that a click on a header-suffix control does not.

The upstream row must call `toggle_file_collapsed`, not `set_file_collapsed`. `toggle_file_collapsed` is pub(crate), so today obelus's row calls the public `set_file_collapsed`, which skips `show_collapsed_header` and does not emit `DiffEvent::FileCollapsed`/`FileExpanded`. A test in crates/obelus-app/tests/reviewed_files.rs shows the pinned-header case still lands on the collapsed header. Nothing in obelus listens for the collapse events yet.

Until the copy is gone, re-diff obelus's `file_header.rs` against gpui's `file_header_bar` on every gpui-kit bump. Check the `old → new` name, `is_single_column` for the line counts, and the `Diff.*File` status labels, which obelus hard-codes in English.

Once it is on the integration branch, replace obelus's `file_header` with `render_header_suffix` for the reviewed tickbox.

Landed through the gpui-kit fork (docs/gpui-kit-fork.md). Done once the change is on the integration branch and its upstream PR is open; obelus-dea0 tracks the release.

- [ ] Topic branch `diff/<topic>` from upstream `main`, with a test in upstream's suite
- [ ] Cherry-picked onto the integration branch; obelus's `Cargo.lock` moved to it
- [ ] Upstream PR opened (agreed with the user first)
- [ ] Drop crates/obelus-app/src/ui/file_header.rs

## Reasons for Scrapping

obelus is taking its own copy of gpui-kit's Diff component (docs/specs/2026-12-16-own-the-diff.md), so this is no longer an upstream change. obelus-jvvt replaces it.
