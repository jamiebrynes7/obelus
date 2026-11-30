---
# obelus-eifj
title: As an agent, I want to file a code diff for review
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-30T15:21:31Z
parent: obelus-255b
blocked_by:
    - obelus-c3u2
    - obelus-dzty
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — CLI: `obelus` (`review`), Session model (snapshots), Error handling

## What to build

`obelus review --title <text> [--base <ref> | --patch <file|->] [DIR]` snapshots a unified patch into a review session. The CLI runs git itself; the daemon never reads a repository.

## Acceptance criteria

- [x] With no flags, the patch is the working tree vs `HEAD`, including untracked files
- [x] `--base <ref>` gives the diff against the merge-base with `<ref>`; `--patch` accepts a file or stdin
- [x] An empty diff, a directory outside a git repo (without `--patch`), or a failing `git` exits 1 with nothing filed
- [x] Verified by committed tests that `nix flake check` runs: CLI tests over throwaway git repos built in the test (staged, unstaged, untracked, `--base`, `--patch -`, and each error case)

## Summary of Changes

- `protocol`: `Subject::Review` (wire and on-disk `{"kind":"review"}`); obelusd stores its snapshot as `snapshot.patch`. No protocol version bump: nothing has shipped.
- `cli`: `obelus review --title <text> [--base <ref> | --patch <file|->] [DIR]`. The working-tree patch copies the real index into a scratch `GIT_INDEX_FILE`, runs `git add --all` there and diffs it against HEAD or the merge-base with `--base`, so staged, unstaged and untracked changes appear and the user index is untouched. The diff flags are pinned (no textconv, ext-diff, colour, relative or custom prefixes) and inherited `GIT_DIR`-style variables are cleared. Group follows the spec (the caller cwd toplevel); DIR only selects the repo to diff and conflicts with `--patch`.
- Empty diff, missing DIR, not-a-repo, failing git (with git stderr), unrelated `--base` history, missing patch file and blank title all exit 1 with nothing filed.
- The CLI integration tests are now one binary (`tests/cli/`). The shared filing steps moved into `commands::submit` and `commands::arguments`.

Follow-ups: obelus-kbkk (rename `Failure::Usage`), obelus-8nch (repos without commits, object store side effect, UTF-8 limit).
