---
# obelus-dzty
title: Organise the obelus CLI into commands and an explicit agent-facing output
status: todo
type: task
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-29T18:32:30Z
parent: obelus-255b
---

CLI stdout is the contract skills consume; it must not move when protocol types change.

## What to build

- `commands/{annotate,review,wait}.rs` (review/wait filled in by their features), `git.rs` (group resolution, later diff snapshots), `output.rs` (CLI-owned output types), `failure.rs`.

## Acceptance criteria

- [ ] `obelus annotate` output comes from an `output.rs` type, not an ad-hoc `json!`
- [ ] Golden tests pin the exact stdout JSON
- [ ] No protocol type is printed directly
