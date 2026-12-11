---
# obelus-585p
title: 'Raise in gpui-kit: full-width line annotations in the split diff view'
status: todo
type: task
priority: normal
created_at: 2026-12-05T15:49:28Z
updated_at: 2026-12-11T16:58:07Z
parent: obelus-yzuw
blocked_by:
    - obelus-kh84
---

Upstream half of obelus-fiti; see that bean for the layout problem.

gpui-component lays out each line annotation inside its own side's column in split view, so an open comment on one side leaves an equally tall blank block in the other. Check whether a newer gpui-kit already renders a line annotation across the full split row; if not, raise it.

- [ ] Checked the latest gpui-kit
Landed through the gpui-kit fork (docs/gpui-kit-fork.md). Done once the change is on the integration branch and its upstream PR is open; obelus-dea0 tracks the release.

- [ ] Topic branch `diff/<topic>` from upstream `main`, with a test in upstream's suite
- [ ] Cherry-picked onto the integration branch; obelus's `Cargo.lock` moved to it
- [ ] Upstream PR opened (agreed with the user first)
