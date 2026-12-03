---
# obelus-lpra
title: Show a file-type icon beside each file in the diff's file tree
status: todo
type: task
priority: low
created_at: 2026-12-03T21:03:14Z
updated_at: 2026-12-03T21:03:14Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

Each file in the diff's file tree (crates/obelus-app/src/ui/file_tree.rs) gets a small icon for its type, chosen from its extension or well-known name: Rust, Nix, Markdown, TOML, YAML, JSON, shell, lock files, images, and a generic file icon otherwise. Folders get a folder icon, open or closed.

Check first what gpui-kit's icon set offers. If it has no file-type icons, adding an icon set is a new dependency or new bundled assets, which has licensing and app-size consequences, so agree the source with the user before adding one. Keep the mapping from file name to icon in one place, with a test, so new types are a one-line change. Icons should sit beside the change-status mark from obelus-iaad without crowding long names (obelus-j6sv).

## Acceptance
- [ ] Files in the tree show an icon for their type, with a generic fallback
- [ ] Folders show a folder icon
- [ ] Icons read well in light and dark
- [ ] The extension-to-icon mapping lives in one place and is tested
- [ ] A UI scenario shows a tree with several file types
