---
# obelus-mhfx
title: Group worktrees of one repository together in the sidebar
status: completed
type: feature
priority: normal
created_at: 2026-12-09T16:06:36Z
updated_at: 2026-12-11T17:26:40Z
parent: obelus-fww2
---

From dogfooding: sessions filed from different worktrees of the same repo (e.g. two paseo worktrees of obelus) land in separate sidebar groups labelled by the worktree folder name, because the CLI's resolve_group (crates/obelus/src/git.rs) uses `git rev-parse --show-toplevel`, which is the worktree's own folder.

The user's proposal: group by git remote first, falling back to the folder.

Settle with the user before building, since it changes the protocol's `group` (spec: "the git toplevel of the caller's working directory, else the working directory itself"; session.rs `group: PathBuf`) and everything that reads it as a path: the sidebar label (group_name = last path component), the group's `~/…` aria label, the session header's group line, and notifications titled and threaded by group.
- Remote first: which remote (origin? the upstream of the current branch?), how it is labelled (owner/repo?), and what the header shows; `group` stops being a path.
- A smaller option that keeps `group` a path: the main checkout, from `git rev-parse --git-common-dir`'s parent, so every worktree groups under the main repo folder even with no remote. Clones in two places would still be two groups.

Todo:
- [x] Decide the grouping key and label with the user
- [x] Update the spec's `group` definition
- [x] Change resolve_group and whatever reads `group` as a path; tests for a linked worktree

Decision (user, 2026-12-11): group by the main checkout, keeping `group` a path. Implemented from `git rev-parse --git-common-dir`: the worktree that dir configures (a submodule's checkout, via `core.worktree`), else its parent when it is named `.git`, else the worktree's own toplevel (a worktree of a bare repository). `git worktree list` was rejected: it reports a submodule's main worktree as `.git/modules/<name>`.

## Summary of Changes

The CLI's resolve_group now groups a session by its repository's main checkout, so sessions from linked worktrees share one sidebar group and notification thread; `group` stays a path, so the protocol and app are unchanged. The main checkout is the worktree the common git dir configures (submodules), else the common dir's parent when it is `.git`, else the worktree's own toplevel (worktrees of a bare repository). The spec's `group` row says so, and that a linked worktree's session shows its main checkout as its group. CLI tests cover a linked worktree, a submodule, a submodule's linked worktree, and a worktree of a bare repo.
