---
# obelus-wqp9
title: User acceptance pass with before/after UI evidence in both implementers
status: completed
type: task
priority: normal
created_at: 2026-11-30T23:56:02Z
updated_at: 2026-12-01T11:22:00Z
parent: obelus-2au4
blocked_by:
    - obelus-utsx
---

**Spec:** `docs/specs/2026-11-30-ui-evidence.md` — Components › The user acceptance step; Components › The `producing-ui-evidence` project skill (before/after, acceptance page); Data flow; Error handling (missing before images)

## What to build

When an implementer agent works a bean that changes what obelus-app renders, it captures `before` renders of the relevant scenarios ahead of changing code and `after` renders once done, under `target/ui-evidence/<bean-id>/`. Before the existing review loop (ontological → code → user code review) it shows the user an acceptance page — the bean's UI-relevant criteria, then per scenario a one-line description and a before | after pair — via `plannotator annotate --gate --json`, and loops until approved. Changes that don't affect rendering skip the step, saying so.

## Acceptance criteria

- [x] `task-implementer` and `orchestrated-implementer` each have an optional "User acceptance" step placed before the subagent reviews, triggered by the agent judging that the change alters rendering, and stating when it is skipped.
- [x] Both skills instruct capturing `before/` ahead of implementation when rendering will change, and `after/` before the acceptance step, pairing images by scenario name.
- [x] The `producing-ui-evidence` skill documents the evidence directory layout, the acceptance page shape (criteria, then per-scenario description and before | after, or "new screen, no before"; "before missing" stated rather than rebuilding the base), and the plannotator loop: approved → continue; annotated → address notes (including image-region notes), re-render after, reopen; dismissed → continue and record in the PR body that acceptance was declined.
- [x] Demonstrated once end to end: a before/after acceptance page for a real scenario opened in plannotator renders both images.

## Notes

- Verified 2026-11-30: plannotator 0.29.6 renders local images by relative and absolute path, and region annotations on an image come back as the image name, pixel region and note.

## Summary of Changes

- `task-implementer` and `orchestrated-implementer` gain Step 5 "User acceptance (when rendering changes)" before the subagent reviews; Step 4 captures `before/` ahead of any code change. Later steps are renumbered; the reviewer agents and `await-done` now name steps by title instead of number. PR bodies gain an `Acceptance: approved | declined | skipped (<reason>)` line.
- The orchestrated variant keys evidence by the dispatched bean id and takes criteria from every bean in the subtree.
- `producing-ui-evidence` documents the evidence directory, the acceptance page template, and the plannotator loop (30-min timeout, socket escalation, routing on `.decision`, image-region notes resolved by relative path, failure treated as declined).
- Demonstrated end to end with `queue-across-groups`: plannotator rendered both images; an image-region note came back as `before/queue-across-groups.png` with its pixel region, and the reopened page was approved.
- Follow-up: obelus-bwul (factor the steps shared by the two implementer skills).
