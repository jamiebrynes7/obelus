---
# obelus-585p
title: 'Raise in gpui-kit: full-width line annotations in the split diff view'
status: todo
type: task
created_at: 2026-12-05T15:49:28Z
updated_at: 2026-12-05T15:49:28Z
parent: obelus-yzuw
---

Upstream half of obelus-fiti; see that bean for the layout problem.

gpui-component lays out each line annotation inside its own side's column in split view, so an open comment on one side leaves an equally tall blank block in the other. Check whether a newer gpui-kit already renders a line annotation across the full split row; if not, raise it.

- [ ] Checked the latest gpui-kit
- [ ] Agree with the user how to raise it (issue or PR)
- [ ] Raised with longbridge/gpui-kit
- [ ] Released in a gpui-kit version
