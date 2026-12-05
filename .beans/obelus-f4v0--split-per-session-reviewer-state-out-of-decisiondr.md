---
# obelus-f4v0
title: Split per-session reviewer state out of DecisionDraft
status: todo
type: task
priority: low
created_at: 2026-12-05T11:24:32Z
updated_at: 2026-12-05T11:24:32Z
---

Spawned by obelus-ukbu's ontological review.

DecisionDraft is named as the draft of the decision, but it now holds two fields that are never sent with the decision: overall_comment_revealed and ReviewedFiles (obelus-ukbu). If a third non-sent per-pending-session concern arrives (scroll position, selected file, ...), split a per-session holder that contains the DecisionDraft, so state outside the decision stops living under 'decision'.

## Todo
- [ ] Decide whether the third concern has arrived before doing this
- [ ] Extract a per-pending-session holder that owns the DecisionDraft and the non-sent state
