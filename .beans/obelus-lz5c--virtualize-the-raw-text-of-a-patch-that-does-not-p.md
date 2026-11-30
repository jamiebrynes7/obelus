---
# obelus-lz5c
title: Virtualize the raw text of a patch that does not parse
status: todo
type: task
created_at: 2026-11-30T23:58:42Z
updated_at: 2026-11-30T23:58:42Z
---

Spawned by obelus-0axh. `ui::diff::raw_patch` builds one div and one fresh String per line on every frame, so a large patch that gpui-kit cannot parse lays out thousands of elements each render. Store the lines once (Vec<SharedString> in `ShownContent::UnparsedPatch`) and render them with `uniform_list`.

- [ ] Raw patch lines are built once, not per frame
- [ ] Rendering is virtualized
- [ ] A gpui test still finds the raw patch and banner
