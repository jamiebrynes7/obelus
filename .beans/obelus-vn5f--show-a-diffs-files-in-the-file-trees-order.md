---
# obelus-vn5f
title: Show a diff's files in the file tree's order
status: todo
type: bug
created_at: 2026-12-09T16:08:26Z
updated_at: 2026-12-09T16:08:26Z
parent: obelus-fww2
---

From dogfooding: the diff viewer and its file tree list files in different orders. The tree follows the spec ("folders first, then files, each by name"), so nix/checks/deny-plannotator.{nix,py} come before CLAUDE.md and flake.nix; the diff keeps the patch's own order (git's byte-wise path order), so CLAUDE.md comes first. Reading top to bottom no longer matches the tree, and next/previous through the tree jumps around the diff.

Lay out the diff's files in the tree's order (one shared ordering for the tree, the diff, find's match order and anything else that walks the files), update the spec to say the diff follows the tree, and add a test with a root file that sorts before a folder byte-wise (e.g. CLAUDE.md vs nix/).
