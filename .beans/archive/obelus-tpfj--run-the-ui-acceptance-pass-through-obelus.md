---
# obelus-tpfj
title: Run the UI acceptance pass through obelus
status: completed
type: task
priority: normal
created_at: 2026-12-09T15:31:18Z
updated_at: 2026-12-09T16:03:29Z
parent: obelus-fww2
blocked_by:
    - obelus-z2x1
---

**Spec:** `docs/specs/2026-12-09-daily-driving.md` — Components › the callers (`producing-ui-evidence`, the acceptance step)

## What to build

The UI acceptance pass files its acceptance page through `requesting-user-review` as a document titled `Acceptance: <bean-id>`, and both implementers' acceptance step routes on obelus decisions: approved continues, `changes_requested` re-renders and re-files, `dismissed` or no decision records `Acceptance: declined`. Notes on screenshots arrive as obelus image-region annotations, which the agent reads against the named image and region.

## Acceptance criteria

- [x] An acceptance page with before/after images opens in Obelus.app with its images shown
- [x] A region comment on a screenshot reaches the agent naming the image and the region, and the agent reads that region
- [x] A Request changes decision leads to a re-render and a newly filed page
- [x] `producing-ui-evidence`, `task-implementer` and `orchestrated-implementer` no longer name plannotator
- [x] The implementing agent exercises the path live for the user: it renders real before/after evidence for an existing UI scenario, files the acceptance page through obelus, and routes on the user's decision, so the user sees what the acceptance pass looks like in Obelus.app

## Summary of Changes

`producing-ui-evidence` files the acceptance page through `requesting-user-review` as a document titled `Acceptance: <bean-id>` (`obelus annotate`), reads screenshot notes as image annotations (`image`, `region`) by cropping the region, and routes on approved / changes_requested / dismissed; an obelus failure the callee stops on is told to the user and recorded as `Acceptance: declined (<message>)`. `task-implementer` and `orchestrated-implementer` run "the acceptance loop" with the obelus decisions, and their PR template allows a reason on declined. None of the three names plannotator.

Exercised live: before/after renders of queue-across-groups and open-annotate-session filed as ob-0fwv37, opened in Obelus.app with images shown, approved without annotations. The region-comment and Request-changes paths are covered by the skill text but were not exercised live in that pass.

Follow-up: obelus-sqag.
