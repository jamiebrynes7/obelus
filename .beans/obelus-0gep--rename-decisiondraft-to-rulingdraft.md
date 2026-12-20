---
# obelus-0gep
title: Rename DecisionDraft to RulingDraft
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-20T10:20:12Z
parent: obelus-04d3
blocked_by:
    - obelus-s0e1
---

Rename `DecisionDraft` to **RulingDraft**, as recorded in `docs/vocabulary.md` (obelus-s0e1): the draft becomes a `Ruling` when sent.

## Scope

- `DecisionDraft` → `RulingDraft`, `ui/decision_draft.rs` → `ruling_draft.rs`, `decision_drafts` → `ruling_drafts`, along with the related methods, test names and helpers (e.g. `render_so_the_decision_draft_exists`, if the `_` sweep has not already renamed it).
- Do it before the obelus-core session extraction, so the moved code carries the final name.
- obelus-f4v0 (splitting non-sent per-case state out of the draft) is related; see the session-extraction task.

## Acceptance criteria

- [ ] No `DecisionDraft` / `decision_draft` identifier remains.
- [ ] Validation passes.


## Related beans

Land before obelus-wbsz (per-case model into obelus-core). See obelus-f4v0.
