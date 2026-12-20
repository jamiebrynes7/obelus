---
# obelus-125n
title: Nest CLI helpers under commands/
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-20T10:20:46Z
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

- [ ] `crates/obelus/src/` holds only `main.rs`, `commands/`, `failure.rs` and the output module(s).
- [ ] Every command is invoked as `commands::<verb>::run`.
- [ ] Validation passes.
