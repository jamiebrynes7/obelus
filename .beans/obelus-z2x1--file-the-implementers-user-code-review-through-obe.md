---
# obelus-z2x1
title: File the implementers' user code review through obelus
status: todo
type: task
priority: normal
created_at: 2026-12-09T15:31:18Z
updated_at: 2026-12-09T15:31:18Z
parent: obelus-fww2
blocked_by:
    - obelus-uaij
---

**Spec:** `docs/specs/2026-12-09-daily-driving.md` — Components › the `requesting-user-review` project skill, the callers (code review)

## What to build

A `requesting-user-review` project skill that files work for user review through obelus (a code review or a document), waits for the decision in the background, routes on `approved` / `changes_requested` / `dismissed` as the spec sets out (triage with verdict and evidence, approve-with-nits handled without re-filing), and stops with a message when obelusd cannot be reached. `task-implementer` and `orchestrated-implementer` use it for their user code review instead of `plannotator-user-code-review`, putting the held subagent findings in the review's description.

## Acceptance criteria

- [ ] Working a bean with `task-implementer` puts its code review in Obelus.app's queue, titled after the bean, with the held findings in the description
- [ ] A Request changes decision with annotations leads the agent to triage each one, apply the confirmed fixes and file a new review
- [ ] An Approve decision carrying annotations gets them handled without filing again
- [ ] With obelusd stopped, the skill tells the user and does not call plannotator
- [ ] Neither implementer skill mentions `plannotator-user-code-review`
