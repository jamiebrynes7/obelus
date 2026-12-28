---
# obelus-kbkk
title: Rename Failure::Usage to name what exit 1 means
status: completed
type: task
priority: low
created_at: 2026-11-30T15:18:43Z
updated_at: 2026-12-26T18:25:37Z
parent: obelus-04d3
---

Spawned by obelus-eifj (ontological review). `Failure::Usage` in crates/obelus/src/failure.rs now covers oversized requests, unreadable files, failed `git` runs, scratch-index I/O and "nothing to review" — none of them usage mistakes. The variant is named after the exit code, not the cause. Rename it to what it means (e.g. `Failure::Local`), or split typed causes such as `GitError` back out instead of flattening them to strings, and keep the spec's exit-code wording in step.

- [x] Choose the name or split
- [x] Apply across the obelus CLI


## Update (2026-12-20)

The code organization audit suggests a typed `UsageError` enum rather than flattened strings. This is part of obelus-lf5n under epic obelus-04d3.

## Summary of Changes

Done in obelus-lf5n. The user chose **local error**: exit 1 means the failure is on the caller's side, exit 2 that it is on the daemon's side. `Failure::Usage(String)` became `Failure::Local(LocalError)`, a typed enum (Unreadable, UnreadableStdin, NotUtf8, NoWorkingDirectory, UnusableImages, UnreadableDescription, BlankDescription, NothingToReview, Git(GitError), NoHome, TooLarge, Refused) that keeps typed sources instead of flattening them to strings. `Exit::Usage` became `Exit::Local`. A dated note in the spec, the requesting-user-review skill's exit table and a new Failures section in docs/vocabulary.md (local error / daemon error, with "usage error" in Words not to use) carry the word.
