---
# obelus-udu9
title: Let CLI commands print stdout output with a non-zero exit code
status: todo
type: task
created_at: 2026-11-30T09:10:34Z
updated_at: 2026-11-30T09:10:34Z
blocking:
    - obelus-p62k
---

Spawned by obelus-dzty's ontological review.

`main.rs` maps `Ok(Output)` to stdout + exit 0 and `Err(Failure)` to stderr + `Failure::exit_code`. The spec's `wait --timeout` prints `{"id": "...", "status": "pending"}` on stdout and exits 3 (docs/specs/2026-11-28-obelus.md), which fits neither side.

## Todo

- [ ] Give each `Output` variant (or a command outcome type) its own exit code so `wait --timeout` is neither a `Failure` writing stdout nor an `Ok` smuggling an exit code
- [ ] Golden test pins stdout and exit 3 for the pending case
