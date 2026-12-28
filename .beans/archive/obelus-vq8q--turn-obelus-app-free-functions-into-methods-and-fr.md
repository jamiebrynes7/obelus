---
# obelus-vq8q
title: Turn obelus-app free functions into methods and From impls
status: completed
type: task
priority: normal
created_at: 2026-12-20T10:19:56Z
updated_at: 2026-12-26T19:27:11Z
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

- [x] Each free constructor and helper listed above is a method, associated fn or trait impl on its type; the wrappers are inlined.
- [x] `ReadState` exists, and no `read: bool` / `unread: bool` parameter remains.
- [x] Views render through `X::render` throughout `ui/`.
- [x] Validation passes, and UI scenarios render unchanged.

## Summary of Changes

obelus-app items now live on their types:

- **Settings.** `Settings::get` / `choose` / `clear_choice` and `SettingsLayer::read` replace the free functions. The `Setting` trait drops `type Value`. `json_file` moves under `settings`, and the app-menu handlers move into `app_menu`.
- **Content.** `ImagesRef::of` replaces `images_ref`. Front matter parses into a `FrontMatter`, which becomes a `Table` through `From`. `LoadFailure` converts with `From<&anyhow::Error>` and `From<ClientError>`; `SessionContent::of` stays `of` (user decision: it parses). `LineCounts` converts with `From<DiffStat>`. `Block::leaf_refs` no longer boxes.
- **Verdict.** A `VerdictPresentation` extension trait, plus `From<Verdict> for VerdictTone`.
- **Read state.** `ReadState { Read, Unread }` lives in `queue::read_state`. `ReadState::of` returns `None` for a decided case. The UI's labels and marker are a `ReadStatePresentation` extension trait. `Link::mark`, `QueueWindow::mark` and `ReadCountdown::determined` take it instead of a bool.
- **Annotation helpers.**
  - `DiffFile::path_on` replaces the free `path_on`.
  - `From<LineRange> for RangeInclusive<usize>` replaces `line_span`.
  - A UI `LocationLabel` trait replaces `line_numbers` / `column_numbers`; the protocol has no `Display`.
  - A `LinesOnSide` extension trait replaces `lines_on`.
  - `TryFrom<RangeInclusive<usize>>` was skipped: it would need a new protocol error variant.
- **UI constructors.** `Excerpt::of`, `ContentsEntry::all_in`, `RecordedRegion::all_in`, `OpenDecision::reviewed_files` and `OpenDecision::recorded_regions`.
- **Rendering.** `FindBar`, `Lightbox`, `ReviewDescription` and `CommentsList` each render through `render`. The table of contents is a `TableOfContents` view, and its navigator constant is now `CONTENTS_NAVIGATOR`.
- **Inlined wrappers.** `redraw_after_this_draw`, `diff()`, `recorded_annotation`, `theme::change_mode`, `Rgb::hsla` and the test-only `start_running`. `no-refresh-while-drawing` now allows a refresh deferred with `on_next_frame`, with a test pinning that a bare refresh beside it is still caught.
- **Smaller items.**
  - `ShownDoc` looks up text in one `text_at` and has a single block-list accessor.
  - `StepDirection::find_from` replaces `step_from`.
  - The free `relay` is renamed `forward_events`.
  - The redundant `Unchanged` arm is dropped (`DiffFileStatus` is non-exhaustive, so the `_` arm stays).
  - The lightbox press takes the event's `Modifiers`, and only the Zoom tool reads them.
  - `SelectionDrag` and `CardAccess` (from `DecisionDraft::card_access` and `LightboxMode::card_access`) replace bools.
  - The column, `ReviewDescription` and `AnnotationDraft` fields are private behind methods.

UI scenarios: 90 of 91 render byte-identically in light and dark. review-file-tree-file-selected varies between runs of the same code (obelus-9kav).

Follow-ups: obelus-9kav, obelus-a3zp, obelus-9459. Unifying the column types is already obelus-mpsl.
