---
# obelus-a2jm
title: 'Raise in gpui-kit: keep a header-row top when rebuild_at_anchor re-anchors'
status: todo
type: task
created_at: 2026-12-05T15:49:28Z
updated_at: 2026-12-05T15:49:28Z
parent: obelus-yzuw
---

Upstream half of obelus-s9wv; see that bean for the analysis.

gpui-kit 0.12's DiffState::set_files_collapsed re-anchors via rebuild_at_anchor, which resolves a header row at the viewport top to that file's first source line and scrolls there, pinning the header over the diff. Have rebuild_at_anchor keep a header-row top, as set_mode already does.

- [ ] Agree with the user how to raise it (issue or PR)
- [ ] Raised with longbridge/gpui-kit
- [ ] Released in a gpui-kit version
