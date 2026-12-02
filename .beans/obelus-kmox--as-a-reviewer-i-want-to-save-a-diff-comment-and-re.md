---
# obelus-kmox
title: As a reviewer, I want to save a diff comment and reopen it to edit
status: todo
type: feature
created_at: 2026-12-02T11:51:40Z
updated_at: 2026-12-02T11:51:40Z
parent: obelus-255b
---

Raised in the end-to-end review of session ob-as7ec3 on 2026-12-02 (review of #47-#49).

Today a diff comment is live text from the moment it opens. It should work like a GitHub review comment: open a comment on the selected lines, write it, then save it. A saved comment shows as finished, and can be reopened to edit it.

Applies to doc comments too, when obelus-07ln lands.

## Acceptance
- [ ] A new comment has a save action; until it is saved it reads as a draft
- [ ] A saved comment reads as finished and can be reopened to edit
- [ ] Only saved comments are sent with the decision, or a draft blocks deciding (settle which)
