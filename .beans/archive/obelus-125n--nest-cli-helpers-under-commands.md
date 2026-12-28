---
# obelus-125n
title: Nest CLI helpers under commands/
status: completed
type: task
priority: normal
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-26T19:11:03Z
parent: obelus-04d3
blocked_by:
    - obelus-lf5n
---

Audit §2, Part 3 step 6. Restructure the CLI's modules.

## Scope

- `commands/annotate/{mod,local_images}.rs`: `local_images.rs` is used only by annotate.
- `commands/review/{mod,git}.rs`: `git.rs` is used only by review and submit; if submit also needs it, put it where both can reach it.
- Each command module exposes `run`, so `commands::annotate::run` replaces the stuttering `commands::annotate::annotate`. (obelus-s0e1 already moves `commands.rs` to `commands/mod.rs` for the `self_named_module_files` lint.)
- Fold `exit.rs` into its user, or keep it with a reason.

## Acceptance criteria

- [x] `crates/obelus/src/` holds only `main.rs`, `commands/` (verbs only), `filing/`, `failure.rs` and the output module(s).
- [x] Every command is invoked as `commands::<verb>::run`.
- [x] Validation passes.

## Summary of Changes

- Each verb exposes `run`: `commands::{annotate,review,wait}::run`, and `commands/` holds only those verbs.
- The scope assumed `local_images` was annotate-only. That was already untrue: `submit` takes `Vec<LocalImage>` and `failure` uses `BadReferences`. The user chose to keep non-verb modules out of `commands/`, so the shared filing machinery moved to `src/filing/`. `submit` and `caller_group` live in `filing/mod.rs` (called as `filing::submit`, which removes the `submit::submit` stutter), with children `git`, `local_images` and `arguments`. The first acceptance criterion was amended to allow `filing/`.
- `exit.rs` is folded into `output.rs`. Exit status is part of what the caller observes, and `Output::exit_code` returns it.
