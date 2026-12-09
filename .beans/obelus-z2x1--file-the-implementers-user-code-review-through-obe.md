---
# obelus-z2x1
title: File the implementers' user code review through obelus
status: completed
type: task
priority: normal
created_at: 2026-12-09T15:31:18Z
updated_at: 2026-12-09T15:47:12Z
parent: obelus-fww2
blocked_by:
    - obelus-uaij
---

**Spec:** `docs/specs/2026-12-09-daily-driving.md` — Components › the `requesting-user-review` project skill, the callers (code review)

## What to build

A `requesting-user-review` project skill that files work for user review through obelus (a code review or a document), waits for the decision in the background, routes on `approved` / `changes_requested` / `dismissed` as the spec sets out (triage with verdict and evidence, approve-with-nits handled without re-filing), and stops with a message when obelusd cannot be reached. `task-implementer` and `orchestrated-implementer` use it for their user code review instead of `plannotator-user-code-review`, putting the held subagent findings in the review's description.

## Acceptance criteria

- [x] Working a bean with `task-implementer` puts its code review in Obelus.app's queue, titled after the bean, with the held findings in the description
- [x] A Request changes decision with annotations leads the agent to triage each one, apply the confirmed fixes and file a new review
- [x] An Approve decision carrying annotations gets them handled without filing again
- [x] With obelusd stopped, the skill tells the user and does not call plannotator
- [x] Neither implementer skill mentions `plannotator-user-code-review`

## Summary of Changes

Added the `requesting-user-review` project skill: it files a code review (`obelus review`, the caller choosing no `--base` for uncommitted work or `--base origin/main` for the branch) or a document (`obelus annotate`), waits with a background `obelus wait --timeout 115m` that re-runs on exit 3 or when the harness stops it (the 2-hour background cap; the spec said no timeout, kept as written by the user's choice), and routes on the decision. `changes_requested` gets each annotation triaged (Confirmed / Partly / Not a bug / Intended) with evidence, then a new session. One with nothing in it asks the user. `approved` gets its nits handled without re-filing. Numbered decisions in a description are answered by number in the overall comment, and unanswered ones are asked about. Failures are split by command, and the skill never falls back to plannotator.

`task-implementer` Step 7 and `orchestrated-implementer` Step 8 use it, with held findings as numbered decisions; orchestrated lists its commits. A dismissed review means stop and ask.

Verified live: this bean's own review (`ob-f72qux`) was filed through the skill, titled after the bean with the held decisions in its description, and its approval came back through the background wait. The request-changes, approve-with-annotations and daemon-down paths are specified but were not exercised.

Follow-ups from the ontological review (pre-existing): obelus-xg4t, obelus-heab.
