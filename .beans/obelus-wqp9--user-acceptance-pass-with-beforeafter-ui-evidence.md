---
# obelus-wqp9
title: User acceptance pass with before/after UI evidence in both implementers
status: todo
type: task
priority: normal
created_at: 2026-11-30T23:56:02Z
updated_at: 2026-11-30T23:56:02Z
parent: obelus-2au4
blocked_by:
    - obelus-utsx
---

**Spec:** `docs/specs/2026-11-30-ui-evidence.md` — Components › The user acceptance step; Components › The `producing-ui-evidence` project skill (before/after, acceptance page); Data flow; Error handling (missing before images)

## What to build

When an implementer agent works a bean that changes what obelus-app renders, it captures `before` renders of the relevant scenarios ahead of changing code and `after` renders once done, under `target/ui-evidence/<bean-id>/`. Before the existing review loop (ontological → code → user code review) it shows the user an acceptance page — the bean's UI-relevant criteria, then per scenario a one-line description and a before | after pair — via `plannotator annotate --gate --json`, and loops until approved. Changes that don't affect rendering skip the step, saying so.

## Acceptance criteria

- [ ] `task-implementer` and `orchestrated-implementer` each have an optional "User acceptance" step placed before the subagent reviews, triggered by the agent judging that the change alters rendering, and stating when it is skipped.
- [ ] Both skills instruct capturing `before/` ahead of implementation when rendering will change, and `after/` before the acceptance step, pairing images by scenario name.
- [ ] The `producing-ui-evidence` skill documents the evidence directory layout, the acceptance page shape (criteria, then per-scenario description and before | after, or "new screen, no before"; "before missing" stated rather than rebuilding the base), and the plannotator loop: approved → continue; annotated → address notes (including image-region notes), re-render after, reopen; dismissed → continue and record in the PR body that acceptance was declined.
- [ ] Demonstrated once end to end: a before/after acceptance page for a real scenario opened in plannotator renders both images.

## Notes

- Verified 2026-11-30: plannotator 0.29.6 renders local images by relative and absolute path, and region annotations on an image come back as the image name, pixel region and note.
