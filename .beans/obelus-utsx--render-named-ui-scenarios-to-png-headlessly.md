---
# obelus-utsx
title: Render named UI scenarios to PNG headlessly
status: todo
type: task
created_at: 2026-11-30T23:56:02Z
updated_at: 2026-11-30T23:56:02Z
parent: obelus-2au4
---

**Spec:** `docs/specs/2026-11-30-ui-evidence.md` — Verified facts; Components › The `ui-scenarios` example; Components › The `producing-ui-evidence` project skill (running and adding scenarios); Error handling (runner cases)

## What to build

An agent can run `cargo run -p obelus-app --example ui-scenarios -- <name>... --out <dir>` and get one PNG per named scenario of the real app, rendered headlessly (no window on screen, no OS permissions) against an isolated test daemon. Scenarios are committed Rust functions; the repo ships with enough of them to prove both a static state and an interaction. The `producing-ui-evidence` skill tells an agent how to run scenarios and write a new one, and CLAUDE.md's Commands section points at it.

## Acceptance criteria

- [ ] Running the example with no scenario names lists the available scenarios and exits 0.
- [ ] A scenario showing the queue sidebar with sessions filed across two groups renders to `<dir>/<name>.png` (1920×1280) with real text, and the output directory is created if missing.
- [ ] A second scenario performs a UI interaction (e.g. scroll or select) before capturing, and its PNG visibly differs from the static one.
- [ ] An unknown scenario name exits non-zero, naming it and listing valid names.
- [ ] A scenario whose wait-until condition misses its deadline writes no PNG; the remaining requested scenarios still run and the process exits non-zero listing the failures.
- [ ] The `producing-ui-evidence` project skill exists, covering listing/running scenarios, writing a new one, and marking target elements with `.role(...)` / `.test_support()`; CLAUDE.md's Commands section has one line pointing to it.
- [ ] The repo's local validation (fmt, clippy `--all-targets -D warnings`, tests, ast-grep) passes with the example included.

## Constraints

- No new dependencies; enabling a feature on an existing one (e.g. `gpui-platform`'s `test-support` in dev-dependencies) is fine.
- Nothing in CI runs the scenarios; they are only compiled.
- No comments in Rust (repo convention).

## Notes

- Working prototypes (outside the repo, may be cleaned up): `/tmp/obelus-shot-research/src/main.rs` (main-thread binary using `current_platform(true).text_system()`), `/private/tmp/gpui-headless-pxQE/crates/obelus-app/tests/screenshot.rs`.
- Element queries only find elements with a role or `.test_support()` — e.g. the sidebar container is not targetable by its id alone today.
- Sharing the wait-until and daemon-filing helpers with the existing queue window tests is preferred if it stays simple.
