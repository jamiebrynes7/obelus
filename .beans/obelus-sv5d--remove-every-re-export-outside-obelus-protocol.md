---
# obelus-sv5d
title: Remove every re-export outside obelus-protocol
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:56Z
updated_at: 2026-12-20T10:20:46Z
parent: obelus-04d3
blocked_by:
    - obelus-s0e1
---

Audit §3, Part 3 step 3. Remove every `pub use` outside obelus-protocol; obelus-protocol is its own task. obelus-s0e1 adds the `no-reexport` ast-grep rule with a ratchet `ignores:` list of today's offenders.

## Scope

Of the 61 `pub use` lines in 15 files, this covers everything except `obelus-protocol/src/lib.rs`:

| File | Instead |
|---|---|
| `obelus-app/src/test_support/mod.rs` (10; was `test_support.rs`) | Move `ui/test_support/*` under `src/test_support/` as `pub mod`s. Production items the tests need (`READ_AFTER`, `AnnotationId`, `START_COMMENT`, `COMMENT_ON_LINE_SELECTION`, `theme::install`) are used from their own modules, which become `pub` behind `test-support`. Drop `install as install_theme`. |
| `obelusd/src/lib.rs:15-21` (7) | Modules become `pub(crate)`, except `pub mod test_support`. Use `crate::clock::Clock` rather than `crate::Clock`. |
| `obelus-diff/src/lib.rs:30-35` (6) | `document`, `decoration`, `state`, `parser` and `line_counts` become `pub` modules (`obelus_diff::document::DiffSide`, …). |
| `obelusd/src/test_support/mod.rs:7-11` (5) | Its submodules become `pub`. |
| `obelus-app/src/content/mod.rs` (5), `queue/mod.rs` (3) | Submodules become `pub(crate)`. |
| `obelus-app/src/lib.rs` (3) | `app` and `assets` become `pub`, or `start` / `open_session_url` / `show_queue_window` move into `lib.rs`. |
| `ui/mod.rs:54-55`, `theme/mod.rs:12-13`, `dock/mod.rs:9` | The modules become `pub(crate)`; `OBELUS` goes private. |
| `obelus-app/src/daemon/mod.rs` | Becomes `src/link.rs`, with no directory. |
| `ui/test_support/listed_sessions.rs:5` | Callers use `ui::sidebar::session_row_id` directly. |
| `obelus-diff/src/test_support.rs` | Becomes `pub mod element_ids`; delete the file. |
| `obelus/tests/cli/support.rs:14` | Import from `obelusd::test_support` directly. |

**Related visibility:**

- `ui::annotation_id` and `ui::diff` get the visibility their real users need.
- `UI_DEADLINE` / `UI_POLL` go private.
- Inside a private module, use `pub(crate)` rather than bare `pub`.

## Acceptance criteria

- [ ] No `pub use` / `pub(crate) use` remains in obelus-app, obelus-diff, obelusd or the CLI tests.
- [ ] Each file's entry is deleted from `no-reexport`'s `ignores:` list, leaving only `crates/obelus-protocol/src/lib.rs` if that task has not landed.
- [ ] `daemon/` is gone (`src/link.rs`), and so is `obelus-diff/src/test_support.rs`.
- [ ] Validation passes.
