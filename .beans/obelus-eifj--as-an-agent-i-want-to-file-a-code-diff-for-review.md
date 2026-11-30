---
# obelus-eifj
title: As an agent, I want to file a code diff for review
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-29T18:32:36Z
parent: obelus-255b
blocked_by:
    - obelus-c3u2
    - obelus-dzty
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — CLI: `obelus` (`review`), Session model (snapshots), Error handling

## What to build

`obelus review --title <text> [--base <ref> | --patch <file|->] [DIR]` snapshots a unified patch into a review session. The CLI runs git itself; the daemon never reads a repository.

## Acceptance criteria

- [ ] With no flags, the patch is the working tree vs `HEAD`, including untracked files
- [ ] `--base <ref>` gives the diff against the merge-base with `<ref>`; `--patch` accepts a file or stdin
- [ ] An empty diff, a directory outside a git repo (without `--patch`), or a failing `git` exits 1 with nothing filed
- [ ] Verified by committed tests that `nix flake check` runs: CLI tests over throwaway git repos built in the test (staged, unstaged, untracked, `--base`, `--patch -`, and each error case)
