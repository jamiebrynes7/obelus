---
# obelus-aa0b
title: Polish the queue window's visual density and secondary text
status: todo
type: task
priority: normal
created_at: 2026-12-02T13:09:42Z
updated_at: 2026-12-02T13:13:15Z
parent: obelus-255b
blocked_by:
    - obelus-tdx5
---

Design reference: draftmux (github.com/raine/draftmux), compared on 2026-12-02 against the `ui-scenarios` renders. None of this changes the spec.

## What to change

- [ ] Type scale: body, sidebar and markdown text one step smaller, closer to native macOS density
- [ ] Secondary text (group labels, paths, ages, comment anchors) consistently muted
- [ ] Pending sidebar rows get a second line like Done rows: a muted line with the kind and size (file count / +N −M, or file name), and a relative age on the right of the title
- [ ] In split view, an open comment does not leave a large empty gap in the opposite column (the draft/saved comment look itself is obelus-kmox)
- [ ] Markdown: cap the reading width, thin rule under h1/h2, tighter list spacing
- [ ] The "Changes requested" amber has enough contrast on the sidebar background (darker shade or a tinted badge)
- [ ] The "Select a session to read it" empty state is centred and muted
- [ ] Before/after renders of every `ui-scenarios` scenario (producing-ui-evidence)
