---
# obelus-qge5
title: Agree on one reviewed set for a decided session's collapse and ticks
status: completed
type: bug
priority: normal
created_at: 2026-12-16T11:48:48Z
updated_at: 2026-12-16T14:07:59Z
parent: obelus-255b
---

Follow-up from obelus-fkfa's ontological review.

When a session's diff is opened, `QueueWindow` seeds which files start collapsed from `decision_drafts.get(id)` (crates/obelus-app/src/ui/window.rs, the `parsed.show(..., reviewed_files, cx)` call), whether the session is still Drafting or already Decided. The reviewed tick, the reviewed progress and the file tree's reviewed labels instead use `reviewed_files_of` (crates/obelus-app/src/ui/content.rs), which counts only a Drafting decision. So two functions decide which reviewed set applies to the open session. A decided session that still has a draft can open with files collapsed while showing no ticks.

## Acceptance
- [x] Collapse at open and the tick, progress and tree labels all use the same rule for which reviewed set applies to a session

## Summary of Changes

`QueueWindow::decision_of(id)` is now the one rule for which decision applies to a session: a pending session's draft, otherwise its queue decision. `open_decision` delegates to it for the shown session and no longer takes a separately computed `decidable` id. `settle_fetch` seeds collapse-at-open through `reviewed_files_of(decision_of(id))`, so collapse, ticks, progress and tree labels agree. The queue observer already drops drafts once a session leaves pending, so the mismatch was latent. Tests pin both halves: a decided session with a leftover draft opens with nothing collapsed, and a pending session reopens with its ticked files collapsed. The ontology review pointed out that the draft gate is still spelled two ways (read: `decision_of`; write: `decidable_session` + `get_mut`). The user chose to leave it as is.
