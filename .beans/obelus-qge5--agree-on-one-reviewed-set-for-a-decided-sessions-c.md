---
# obelus-qge5
title: Agree on one reviewed set for a decided session's collapse and ticks
status: todo
type: bug
created_at: 2026-12-16T11:48:48Z
updated_at: 2026-12-16T11:48:48Z
parent: obelus-255b
---

Follow-up from obelus-fkfa's ontological review.

When a session's diff is opened, `QueueWindow` seeds which files start collapsed from `decision_drafts.get(id)` (crates/obelus-app/src/ui/window.rs, the `parsed.show(..., reviewed_files, cx)` call), whether the session is still Drafting or already Decided. The reviewed tick, the reviewed progress and the file tree's reviewed labels instead use `reviewed_files_of` (crates/obelus-app/src/ui/content.rs), which counts only a Drafting decision. So two functions decide which reviewed set applies to the open session. A decided session that still has a draft can open with files collapsed while showing no ticks.

## Acceptance
- [ ] Collapse at open and the tick, progress and tree labels all use the same rule for which reviewed set applies to a session
