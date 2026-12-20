---
# obelus-kbkk
title: Rename Failure::Usage to name what exit 1 means
status: todo
type: task
priority: low
created_at: 2026-11-30T15:18:43Z
updated_at: 2026-12-20T10:20:32Z
parent: obelus-04d3
---

Spawned by obelus-eifj (ontological review). `Failure::Usage` in crates/obelus/src/failure.rs now covers oversized requests, unreadable files, failed `git` runs, scratch-index I/O and "nothing to review" — none of them usage mistakes. The variant is named after the exit code, not the cause. Rename it to what it means (e.g. `Failure::Local`), or split typed causes such as `GitError` back out instead of flattening them to strings, and keep the spec's exit-code wording in step.

- [ ] Choose the name or split
- [ ] Apply across the obelus CLI


## Update (2026-12-20)

The code organization audit suggests a typed `UsageError` enum rather than flattened strings. This is part of obelus-lf5n under epic obelus-04d3.
