---
# obelus-udu9
title: Let CLI commands print stdout output with a non-zero exit code
status: completed
type: task
priority: normal
created_at: 2026-11-30T09:10:34Z
updated_at: 2026-11-30T09:43:04Z
blocking:
    - obelus-p62k
---

Spawned by obelus-dzty's ontological review.

`main.rs` maps `Ok(Output)` to stdout + exit 0 and `Err(Failure)` to stderr + `Failure::exit_code`. The spec's `wait --timeout` prints `{"id": "...", "status": "pending"}` on stdout and exits 3 (docs/specs/2026-11-28-obelus.md), which fits neither side.

## Todo

- [x] Give each `Output` variant (or a command outcome type) its own exit code so `wait --timeout` is neither a `Failure` writing stdout nor an `Ok` smuggling an exit code
- [x] ~~Golden test pins stdout and exit 3 for the pending case~~ moved to obelus-p62k: `wait` does not exist yet, and p62k's acceptance criteria already require `--timeout` to print the pending JSON and exit 3 under committed tests

## Summary of Changes

`Output::exit_code` gives each stdout outcome its own exit code, beside `Failure::exit_code`, and `main` returns it instead of a hard-coded success. `Filed` exits 0, which the existing annotate golden tests pin. The match is exhaustive, so `wait`'s pending variant must declare exit 3 where it is defined, with no `Failure` writing stdout and no side-channel code.

The exit-3 golden test needs `obelus wait`, which does not exist yet; it lands with obelus-p62k, whose acceptance criteria already require it. Follow-up obelus-k9ej collects the spec's exit-code table into one CLI-owned type.
