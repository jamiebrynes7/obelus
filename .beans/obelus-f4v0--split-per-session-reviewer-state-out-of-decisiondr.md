---
# obelus-f4v0
title: Split per-session reviewer state out of DecisionDraft
status: todo
type: task
priority: low
created_at: 2026-12-05T11:24:32Z
updated_at: 2026-12-20T10:20:32Z
parent: obelus-04d3
---

Spawned by obelus-ukbu's ontological review.

DecisionDraft is named as the draft of the decision, but it now holds two fields that are never sent with the decision: overall_comment_revealed and ReviewedFiles (obelus-ukbu). If a third non-sent per-pending-session concern arrives (scroll position, selected file, ...), split a per-session holder that contains the DecisionDraft, so state outside the decision stops living under 'decision'.

## Todo
- [ ] Decide whether the third concern has arrived before doing this
- [ ] Extract a per-pending-session holder that owns the DecisionDraft and the non-sent state


## Update (2026-12-20)

The code-organization epic obelus-04d3 moves the draft model into the new gpui-free obelus-core crate (obelus-wbsz), with draft text as a plain `String`. `DecisionDraft` becomes **RulingDraft** (obelus-0gep). obelus-wbsz is the natural place for the per-case holder this bean proposes; do it there or record why not.
