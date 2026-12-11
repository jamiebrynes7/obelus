---
# obelus-a2jm
title: 'Raise in gpui-kit: keep a header-row top when rebuild_at_anchor re-anchors'
status: todo
type: task
priority: normal
created_at: 2026-12-05T15:49:28Z
updated_at: 2026-12-11T16:58:07Z
parent: obelus-yzuw
blocked_by:
    - obelus-kh84
---

Upstream half of obelus-s9wv; see that bean for the analysis.

gpui-kit 0.12's DiffState::set_files_collapsed re-anchors via rebuild_at_anchor, which resolves a header row at the viewport top to that file's first source line and scrolls there, pinning the header over the diff. Have rebuild_at_anchor keep a header-row top, as set_mode already does.

Landed through the gpui-kit fork (docs/gpui-kit-fork.md). Done once the change is on the integration branch and its upstream PR is open; obelus-dea0 tracks the release.

- [ ] Topic branch `diff/<topic>` from upstream `main`, with a test in upstream's suite
- [ ] Cherry-picked onto the integration branch; obelus's `Cargo.lock` moved to it
- [ ] Upstream PR opened (agreed with the user first)
