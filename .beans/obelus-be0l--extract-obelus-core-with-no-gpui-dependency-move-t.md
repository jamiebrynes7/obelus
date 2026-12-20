---
# obelus-be0l
title: 'Extract obelus-core with no gpui dependency: move the domain modules'
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-20T10:20:13Z
parent: obelus-04d3
blocked_by:
    - obelus-sv5d
    - obelus-vq8q
    - obelus-30ne
---

Audit §8 and Part 3 step 5, first half: create the **obelus-core** crate and move obelus-app's gpui-free domain code into it as pure moves. obelus-core has no gpui dependency, so Cargo enforces the domain/presentation split. It replaces the `no-gpui-in-view-models` ast-grep rule.

## Scope

- **New crate:** `crates/obelus-core`, a workspace member with no `gpui` / `gpui_kit` / `obelus-diff` dependency. obelus-app depends on it.
- **Pure moves** (by then `queue/` is `docket/`, after the docket rename):
  - `docket/`: today's `queue/` (`Docket`, `PendingOrder`, `DecidedIds`, `ReadCountdown`) plus `ReadState`. Read state belongs with the docket.
  - `document/`: today's `content/*` minus `open_session`. Group it as `document/{mod,table,front_matter,image,doc_ref,raw_html}.rs` and drop the mixed `markdown_*` / `doc_*` prefixes. Place `impl Block` / `impl BlockKind` next to their types, and cut down the 8 `pub(super)` helpers in `markdown.rs`.
  - `find/`: `FindQuery`, match stepping, `StepDirection`.
  - `review/`: `FileChange` (minus `FileChange::color`, which becomes a ui-side extension trait), file-tree items, `LineCounts`, `ReviewedFiles`, `AnnotationId`, `Excerpt`, `image_zoom`, `session_labels`, and the line-selection model (`start_comment_drag`, `line_number_press`).
- **Design question to settle with the user before moving.** Several of these files import `gpui_kit` (`SharedString`, `ElementId`, `Hsla`, `Point`, `TreeItem`, `ThemeColor`) or obelus-diff types (`DiffSide`, `DiffLineRange`, `DiffLinePosition`, `DiffFile`, `DiffFileStatus`, `LineCountRuns`, `DiffEvent`), and obelus-diff's `document.rs` / `parser.rs` themselves use gpui. The options:
  - move obelus-diff's model (document + parser) into obelus-core or a gpui-free crate, or
  - keep diff-model-dependent files in obelus-app, or
  - convert at the boundary.

  Ask the user before choosing. `SharedString` → `String` / `Arc<str>`; gpui-specific pieces (`TreeItem`, colours, `ElementId`) stay ui-side as conversions or extension traits.
- **Dependency rule:** obelus-core never imports obelus-app, gpui or `Context<_>`. Delete `ast-grep/rules/no-gpui-in-view-models.yml` and its tests once `queue/` and `content/` have left obelus-app.
- **Docs:** add obelus-core to `CLAUDE.md`'s Layout section.
- **Tests:** unit tests move with their modules.

## Acceptance criteria

- [ ] `crates/obelus-core` exists; `cargo tree -p obelus-core` shows no gpui, gpui_kit or obelus-diff.
- [ ] The listed modules live in obelus-core; obelus-app's `queue/` and `content/` directories are gone, and the moved `ui/` files are gone from `ui/`.
- [ ] Presentation-only helpers (`FileChange::color`, verdict colours) are extension traits in obelus-app.
- [ ] `no-gpui-in-view-models` and its rule tests are deleted.
- [ ] `CLAUDE.md` Layout mentions obelus-core.
- [ ] The obelus-diff model question is decided with the user and recorded in this bean.
- [ ] Validation passes, and UI scenarios render unchanged.


## Related beans

- Blocked by obelus-sv5d (re-exports gone), obelus-vq8q (methods first) and obelus-30ne (docket name).
- Followed by obelus-wbsz.
