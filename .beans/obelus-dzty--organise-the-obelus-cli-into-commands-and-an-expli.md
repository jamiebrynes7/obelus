---
# obelus-dzty
title: Organise the obelus CLI into commands and an explicit agent-facing output
status: completed
type: task
priority: normal
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-30T09:10:34Z
parent: obelus-255b
---

CLI stdout is the contract skills consume; it must not move when protocol types change.

## What to build

- `commands/{annotate,review,wait}.rs` (review/wait filled in by their features), `git.rs` (group resolution, later diff snapshots), `output.rs` (CLI-owned output types), `failure.rs`.

## Acceptance criteria

- [x] `obelus annotate` output comes from an `output.rs` type, not an ad-hoc `json!`
- [x] Golden tests pin the exact stdout JSON
- [x] No protocol type is printed directly

## Summary of Changes

- `annotate` moved to `commands/annotate.rs`; `group.rs` renamed to `git.rs`. `commands/review.rs` and `commands/wait.rs` are left to their features.
- New `output.rs` owns the agent-facing stdout: a closed `Output` enum (untagged) with `Filed { id: String }`, built from `SessionId` so no protocol type is serialized to stdout. `main` can only print through `Output::render`.
- Golden tests: a unit test pins `{"id":"ob-abc123"}`, and the end-to-end annotate test pins exact stdout bytes against the id the daemon stored.
- Follow-up filed for outputs that carry a non-zero exit (`wait --timeout`).
