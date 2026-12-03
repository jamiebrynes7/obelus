---
# obelus-iaad
title: Show in the diff's file tree whether each file was added, modified, removed or moved
status: completed
type: feature
priority: normal
created_at: 2026-12-03T21:01:46Z
updated_at: 2026-12-03T22:14:25Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

Each file in the diff's file tree (crates/obelus-app/src/ui/file_tree.rs) shows how the patch changed it: added, modified, removed, or moved (renamed). Use a small coloured letter or icon after the name (e.g. A / M / D / R, as editors' source control views do), with an accessible name. Use the theme's added and removed colours (see obelus-lzmh). A moved file shows its old path too, e.g. on hover or as "old → new".

Feasibility of moved: the patch already carries it. `obelus review` runs `git diff --cached` (crates/obelus/src/git.rs) without `--no-renames`, so with git's default `diff.renames` a rename arrives as `rename from` / `rename to` headers. crates/obelus-protocol/src/diff_stat.rs already has a test patch with them. Added and removed files carry `new file mode` / `deleted file mode`. Two things to check:
- whether gpui-kit's parsed diff files expose this status, or obelus must read it from the patch headers itself;
- a user whose git config sets `diff.renames=false` gets add plus delete instead of a move. Decide whether `obelus review` should pass `--find-renames` explicitly. That changes what the CLI files, so confirm it with the user.

A patch passed with `--patch` carries whatever its author's git produced.

## Acceptance
- [x] The file tree marks each file as added, modified, removed or moved
- [x] A moved file shows its old path
- [x] The marks have accessible names and work in light and dark
- [x] Tests cover each status, parsed from a patch, and a UI scenario shows them

## Decisions

- `obelus review` passes `--find-renames` explicitly (confirmed by the user, 2026-12-03), so a `diff.renames=false` config still yields moves.
- gpui-kit's `DiffFile` exposes `status()` and `original_path()`; the marks read those rather than the patch headers.
- Colours: the theme's `success` (added) and `danger` (removed), which gpui-kit's diff uses for added and removed lines.

## Summary of Changes

- `obelus review` passes `--find-renames`, so a `diff.renames=false` config still files a rename (CLI test pins it).
- New `ui/file_change.rs`: `FileChange` (Added, Modified, Deleted, Renamed { from }, Copied { from }) read from gpui-kit's `DiffFile::status()` and `original_path()`, using the diff file header's words. `FileChanges` maps each path to its change; a Deleted and an Added for one path (a type change) merge into Modified.
- `ui/change_colors.rs` defines the app's added (theme success) and removed (theme danger) colours once, for obelus-lzmh to reuse.
- Each file tree row ends in a 10px coloured ring with a lighter fill (added and copied green, modified amber, deleted red, renamed magenta), with an accessible name such as "Renamed from <old path>". Hovering a renamed or copied row shows old path → new path.
- Tests: unit tests for every status parsed from a git-generated fixture, integration tests for the marks and the rename tooltip, scenarios `review-file-tree-file-changes` and `review-file-tree-renamed-file-on-hover`. The spec describes both behaviours.
- The user approved the design after two rounds: rings instead of letters, renamed in purple, then larger rings with a thinner stroke and a fill.
- Follow-up: obelus-r3lb (check that VoiceOver reads the mark).
