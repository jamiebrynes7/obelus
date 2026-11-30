---
# obelus-8nch
title: Make obelus review cover new repos and leave the object store alone
status: todo
type: task
priority: low
created_at: 2026-11-30T15:21:25Z
updated_at: 2026-11-30T15:21:25Z
---

Deferred from obelus-eifj code review (suggestions 1, 2, 6).

- A repo with no commits cannot be reviewed: `rev-parse --verify HEAD^{commit}` fails and `obelus review` exits 1. Fall back to the empty tree when HEAD does not resolve.
- `git add --all` into the scratch index writes blobs for every changed and untracked file into the user's `.git/objects` (unreachable, gc'd later). Point `GIT_OBJECT_DIRECTORY` at the scratch dir with the real store as an alternate to leave the repo untouched.
- A working tree with non-UTF-8 content, or a non-UTF-8 `--patch`, fails the whole review (the protocol snapshot is a String). Pin the exit-1 behaviour and message with a test, or decide on a lossless encoding.

- [ ] Empty-tree fallback for repos without commits
- [ ] Scratch object directory
- [ ] Pin or lift the UTF-8 limitation
