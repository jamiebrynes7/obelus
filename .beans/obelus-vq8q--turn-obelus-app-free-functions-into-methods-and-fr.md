---
# obelus-vq8q
title: Turn obelus-app free functions into methods and From impls
status: todo
type: task
created_at: 2026-12-20T10:19:56Z
updated_at: 2026-12-20T10:19:56Z
parent: obelus-04d3
---

Audit §1a, §1b, §1d and §7, Part 3 step 4, for obelus-app. Free functions become methods or `From` impls, and one-call wrappers are inlined. Land this before the obelus-core extraction, so the moves carry methods rather than loose fns.

## Scope

- **Free constructors:**
  - `excerpt()` → `Excerpt::of`
  - `contents_of()` → `ContentsEntry::all_in`
  - `recorded_regions()` → `RecordedRegion::all_in`
  - `images_ref()` → `ImagesRef::of`
  - `front_matter_table()` → `Table::of_front_matter`
  - `read_layer()` → `SettingsLayer::read`
- **Conversions become `From`:**
  - `LoadFailure::of` and `SessionContent::of` (`content/open_session.rs:50/67`)
  - `failure_of` → `From<ClientError> for LoadFailure`
  - `LineCounts::of_stat`
  - Keep `of` for derived views such as `PendingOrder::of`.
- **`ui/verdict.rs:14-64`:** `From<Verdict> for VerdictTone`, plus a presentation-side `Verdict` extension trait.
- **`ui/read_state.rs`:** `enum ReadState { Read, Unread }` with methods, replacing `read: bool`. This also removes the bool parameters on `Link::mark` / `Queue::mark` / `ReadCountdown::determined`.
- **`ui/annotation.rs:112-431` helpers over protocol/diff types:**
  - `lines_on`, `line_span` and `path_on` become methods on those types.
  - `line_numbers` becomes a `Display` impl.
  - Use `TryFrom<RangeInclusive<usize>>` where it fits.
- **`OpenDecision::reviewed_files()` / `recorded_regions()`.** These are implemented today in `ui/content.rs:204`, `lightbox.rs:415` and `markdown.rs:108`.
- **One render convention.** `render_x(model: &X, ..)` (`find_bar.rs:104`, `lightbox.rs:427`, `comments_column.rs:160`, `review_description.rs:25`, `table_of_contents.rs:78`) becomes `X::render(..)`, like `Navigator::render`.
- **`Settings` associated fns** replace the free `get` / `set` / `reset` / `choose` (`settings/mod.rs:67-88`). Simplify the `Setting` trait (`type Value` is always `Self`).
- **Inline one-call wrappers:**
  - `ui/redraw.rs`
  - `ui/diff.rs:355` `diff()`
  - `recorded_annotation`
  - `theme::change_mode`
  - `start_running`
  - `Rgb::hsla()`
- **Smaller items:**
  - The repeated `ShownDoc` text lookup and its two `ScrollHandle` accessors.
  - `step_from` → `StepDirection::find_from`.
  - Rename the free `relay` in `link.rs`.
  - `Block::leaf_refs` stops boxing.
  - Drop the redundant `file_change.rs:27-28` arm.
  - `press_in_lightbox(zooming_out: bool)`, `drag_from_start_comment(extending: bool)` and `AnnotationCard::render(editable: bool)` take enums.
  - The `pub` fields mutated from outside (`comments_column.hidden` at 10 sites, `ReviewDescription.collapsed`, `AnnotationDraft.anchor`) become methods.
  - `json_file.rs` moves under `settings`, its only consumer.
  - The app-menu handlers in `app.rs:100-124` join `app_menu.rs`.

## Acceptance criteria

- [ ] Each free constructor and helper listed above is a method, associated fn or trait impl on its type; the wrappers are inlined.
- [ ] `ReadState` exists, and no `read: bool` / `unread: bool` parameter remains.
- [ ] Views render through `X::render` throughout `ui/`.
- [ ] Validation passes, and UI scenarios render unchanged.
