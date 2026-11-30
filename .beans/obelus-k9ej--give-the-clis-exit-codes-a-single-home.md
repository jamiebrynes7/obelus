---
# obelus-k9ej
title: Give the CLI's exit codes a single home
status: completed
type: task
priority: normal
created_at: 2026-11-30T09:42:56Z
updated_at: 2026-11-30T11:33:47Z
---

Spawned by obelus-udu9's reviews.

The spec states one exit-code table (docs/specs/2026-11-28-obelus.md: `0` success, `1` usage, `2` daemon/unknown id/protocol, `3` wait timed out). The `obelus` CLI maps it in three places with bare integers: `Failure::exit_code` (1, 2), `Output::exit_code` (0, and 3 once `wait` lands), and clap's usage-error path in `main.rs` (a second, independent 1). Nothing stops a later variant from reusing a code that means something else, e.g. a `Failure` choosing 3 and making pending indistinguishable from an error.

Cheaper to do before obelus-p62k adds `Pending => 3`.

## Todo

- [x] One CLI-owned type names the spec's exit codes; `Output::exit_code`, `Failure::exit_code` and the clap usage path all map through it
- [x] A unit test pins the mapping from that type to the spec's numbers

## Summary of Changes

`crates/obelus/src/exit.rs` adds `Exit { Success, Usage, Daemon }`, the one CLI-owned home for the spec's exit-code table. It implements `Termination`, so `main` returns `Exit` directly. `Output::exit_code`, `Failure::exit_code` and both clap paths (usage error and `--help`/`--version`) return `Exit`, so no bare integer is left outside `Exit::code`. A unit test checks every variant against an exhaustive spec table, so adding a variant (obelus-p62k's `Pending => 3`) breaks compilation of the test until 3 is pinned.

`Exit` is one flat set: `Failure::exit_code` returning `Exit::Pending` would be a visible wrong arm rather than a wrong integer, but the type does not forbid it. Splitting outcome and failure exits into separate types was considered and left out as more machinery than one exhaustive match per side warrants.
