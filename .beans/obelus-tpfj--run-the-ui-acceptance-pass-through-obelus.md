---
# obelus-tpfj
title: Run the UI acceptance pass through obelus
status: todo
type: task
priority: normal
created_at: 2026-12-09T15:31:18Z
updated_at: 2026-12-09T15:49:45Z
parent: obelus-fww2
blocked_by:
    - obelus-z2x1
---

**Spec:** `docs/specs/2026-12-09-daily-driving.md` — Components › the callers (`producing-ui-evidence`, the acceptance step)

## What to build

The UI acceptance pass files its acceptance page through `requesting-user-review` as a document titled `Acceptance: <bean-id>`, and both implementers' acceptance step routes on obelus decisions: approved continues, `changes_requested` re-renders and re-files, `dismissed` or no decision records `Acceptance: declined`. Notes on screenshots arrive as obelus image-region annotations, which the agent reads against the named image and region.

## Acceptance criteria

- [ ] An acceptance page with before/after images opens in Obelus.app with its images shown
- [ ] A region comment on a screenshot reaches the agent naming the image and the region, and the agent reads that region
- [ ] A Request changes decision leads to a re-render and a newly filed page
- [ ] `producing-ui-evidence`, `task-implementer` and `orchestrated-implementer` no longer name plannotator
- [ ] The implementing agent exercises the path live for the user: it renders real before/after evidence for an existing UI scenario, files the acceptance page through obelus, and routes on the user's decision, so the user sees what the acceptance pass looks like in Obelus.app
