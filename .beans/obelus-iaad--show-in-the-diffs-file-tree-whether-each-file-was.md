---
# obelus-iaad
title: Show in the diff's file tree whether each file was added, modified, removed or moved
status: todo
type: feature
priority: normal
created_at: 2026-12-03T21:01:46Z
updated_at: 2026-12-03T21:01:46Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

Each file in the diff's file tree (crates/obelus-app/src/ui/file_tree.rs) shows how the patch changed it: added, modified, removed, or moved (renamed). Use a small coloured letter or icon after the name (e.g. A / M / D / R, as editors' source control views do), with an accessible name. Use the theme's added and removed colours (see obelus-lzmh). A moved file shows its old path too, e.g. on hover or as "old → new".

Feasibility of moved: the patch already carries it. `obelus review` runs `git diff --cached` (crates/obelus/src/git.rs) without `--no-renames`, so with git's default `diff.renames` a rename arrives as `rename from` / `rename to` headers. crates/obelus-protocol/src/diff_stat.rs already has a test patch with them. Added and removed files carry `new file mode` / `deleted file mode`. Two things to check:
- whether gpui-kit's parsed diff files expose this status, or obelus must read it from the patch headers itself;
- a user whose git config sets `diff.renames=false` gets add plus delete instead of a move. Decide whether `obelus review` should pass `--find-renames` explicitly. That changes what the CLI files, so confirm it with the user.

A patch passed with `--patch` carries whatever its author's git produced.

## Acceptance
- [ ] The file tree marks each file as added, modified, removed or moved
- [ ] A moved file shows its old path
- [ ] The marks have accessible names and work in light and dark
- [ ] Tests cover each status, parsed from a patch, and a UI scenario shows them
