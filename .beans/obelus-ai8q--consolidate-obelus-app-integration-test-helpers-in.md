---
# obelus-ai8q
title: Consolidate obelus-app integration test helpers into one shared support module
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:56Z
updated_at: 2026-12-20T10:20:12Z
parent: obelus-04d3
blocked_by:
    - obelus-s0e1
---

Audit §5 ("obelus-app integration tests"), Part 3 step 1. The 16 obelus-app integration test binaries each copy the same helpers. Consolidate them.

## Scope

- **One test binary.** Turn `crates/obelus-app/tests/*.rs` into one `tests/app/main.rs` with a module per area plus `support.rs`, which links once instead of 16 times. The alternative is to move the helpers into `obelus_app::test_support`; pick whichever keeps `test_support` limited to what scenarios and other crates also need.
- **Fold in the copied helpers:**
  - `fn act(cx, window, f)`, in 8 files with 4 different signatures
  - `fn open(..)`, which waits for the session to be listed and then clicks its row: 7 copies plus 12 inlined copies of the wait
  - `decision_json`, 3 byte-identical copies
  - `approve`, `shown`, `request_changes`, `has_comment_box` and other helpers copied 2–3 times each
- **Duplicate config builders:** `test_support/starting_the_app.rs:11` `test_config` duplicates `Config::new`, and `ui/window.rs:1323` builds the config by hand again.
- **`window.rs` unit tests:**
  - `if let Err(error) = waited { panic!("{error:#}") }` is written 4 times (`:1379/1390/1406/1448`); use `test_support::wait_until`.
  - The `gpui_kit::init` + `obelus_diff::init` setup appears in 6 modules.
- **`(_root, home)` pairs** become a `TempHome` type that owns both.
- **Menu picker:** `ui/test_support/verdict_menu.rs:26` and `row_menu.rs:26` share one "pick a menu item" body, and `verdict_menu` should use `POPUP_MENU_ID`.
- **Comment-diff fixture:** the free `const fn` builders in `tests/comment_on_diff.rs:29-61` become `Line::new`, `Line::shown` and so on.
- **Existing beans this covers or should land with:**
  - obelus-tc8e: one `start_app` against a TestDaemon
  - obelus-zrcw: shared draw-only-requested-frames helpers
  - obelus-fbeo: the `wait_until_*` naming
  - obelus-tmyb: the shared first-header check and long-file fixture
  - obelus-frbm: find a listed row by id

  Close each one that this work completes.

## Acceptance criteria

- [ ] obelus-app integration tests build as one binary, or every helper listed above lives once in shared support.
- [ ] `act`, `open`, `decision_json`, `approve`, `shown`, `request_changes` and `has_comment_box` each have exactly one definition.
- [ ] `test_config` is gone in favour of `Config::new`, and so is the hand-built config in `window.rs`.
- [ ] `window.rs` tests use `wait_until` and one shared init.
- [ ] obelus-tc8e, obelus-zrcw, obelus-fbeo and obelus-tmyb are completed or explicitly left with a reason.
- [ ] The `no-sibling-test-module` / `underscore-name-one-word` ratchet `ignores:` entries for every file this touches and fixes are deleted.
- [ ] Validation passes.


## Related beans

obelus-tc8e, obelus-zrcw, obelus-fbeo, obelus-tmyb, obelus-frbm.
