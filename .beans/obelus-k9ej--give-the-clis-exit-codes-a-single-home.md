---
# obelus-k9ej
title: Give the CLI's exit codes a single home
status: todo
type: task
created_at: 2026-11-30T09:42:56Z
updated_at: 2026-11-30T09:42:56Z
---

Spawned by obelus-udu9's reviews.

The spec states one exit-code table (docs/specs/2026-11-28-obelus.md: `0` success, `1` usage, `2` daemon/unknown id/protocol, `3` wait timed out). The `obelus` CLI maps it in three places with bare integers: `Failure::exit_code` (1, 2), `Output::exit_code` (0, and 3 once `wait` lands), and clap's usage-error path in `main.rs` (a second, independent 1). Nothing stops a later variant from reusing a code that means something else, e.g. a `Failure` choosing 3 and making pending indistinguishable from an error.

Cheaper to do before obelus-p62k adds `Pending => 3`.

## Todo

- [ ] One CLI-owned type names the spec's exit codes; `Output::exit_code`, `Failure::exit_code` and the clap usage path all map through it
- [ ] A unit test pins the mapping from that type to the spec's numbers
