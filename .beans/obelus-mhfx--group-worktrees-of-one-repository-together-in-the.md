---
# obelus-mhfx
title: Group worktrees of one repository together in the sidebar
status: todo
type: feature
created_at: 2026-12-09T16:06:36Z
updated_at: 2026-12-09T16:06:36Z
parent: obelus-fww2
---

From dogfooding: sessions filed from different worktrees of the same repo (e.g. two paseo worktrees of obelus) land in separate sidebar groups labelled by the worktree folder name, because the CLI's resolve_group (crates/obelus/src/git.rs) uses `git rev-parse --show-toplevel`, which is the worktree's own folder.

The user's proposal: group by git remote first, falling back to the folder.

Settle with the user before building, since it changes the protocol's `group` (spec: "the git toplevel of the caller's working directory, else the working directory itself"; session.rs `group: PathBuf`) and everything that reads it as a path: the sidebar label (group_name = last path component), the group's `~/…` aria label, the session header's group line, and notifications titled and threaded by group.
- Remote first: which remote (origin? the upstream of the current branch?), how it is labelled (owner/repo?), and what the header shows; `group` stops being a path.
- A smaller option that keeps `group` a path: the main checkout, from `git rev-parse --git-common-dir`'s parent, so every worktree groups under the main repo folder even with no remote. Clones in two places would still be two groups.

Todo:
- [ ] Decide the grouping key and label with the user
- [ ] Update the spec's `group` definition
- [ ] Change resolve_group and whatever reads `group` as a path; tests for a linked worktree
