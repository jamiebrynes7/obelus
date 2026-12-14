---
# obelus-1wsm
title: Fix in-session what a change introduces instead of filing a follow-up
status: completed
type: task
priority: normal
created_at: 2026-12-06T17:07:46Z
updated_at: 2026-12-06T17:10:23Z
---

The implementer skills let agents file follow-up beans for work they should have done in the session. Of the five follow-ups filed under obelus-mf3m, three were about the change that filed them: obelus-xjfn (a hover card qah8 had just added), obelus-f864 (a hazard w7pp's own change created) and obelus-h788 (edge cases in the feature 3zeb had just written).

The wording that allows it, in both `.claude/skills/orchestrated-implementer/SKILL.md` and `.claude/skills/task-implementer/SKILL.md`:

- Step 6, review triage: "For Suggestions, apply the worthwhile ones and offer the rest to the user as optional follow-up beans." "Worthwhile" is undefined.
- Step 6, ontology triage (orchestrated only): Entrenched items — "you are running unattended, so do not widen the branch's scope to fix one — file it as a bean". The reason is wrong: the user attends each workspace at Step 2 and the Step 8 code review.
- Step 7.3 / 8.3, "File deferred follow-up beans now": lists "a hardening gap, an edge case out of scope" as things to punt, with no test for what counts as out of scope.
- The only fix-it-now rule is for Introduced ontology findings ("cheap now and expensive after the concept has spread"); the same cost argument applies to code-review findings but is never used.

## Intended rule

- Default to fixing: anything in code or behaviour this branch adds or changes is fixed on this branch, including review Suggestions.
- File a follow-up only when it is in code the change did not touch, or it needs a user decision (spec change, new wire code, scope change).
- When it needs a user decision, raise it at the user code review step instead of filing silently; the answer will often be "do it here".
- Drop the "running unattended" justification from the Entrenched rule.

Keep the mechanics of filing (before the commit, in this PR, Follow-ups: line) unchanged. Keep the two skills consistent with each other. Follow the writing-claude-directives skill.

- [x] orchestrated-implementer: review and ontology triage default to fixing in-session
- [x] orchestrated-implementer: follow-up filing limited to untouched code or user decisions, raised at code review
- [x] task-implementer: the same changes
- [x] the two skills agree

## Summary of Changes

Both implementer skills now open Step 6 triage with a 'default to fixing on this branch' rule: a finding this branch caused, exposed or deepened is fixed here whatever its tier or severity, Suggestions included and wherever the fix lands. A finding leaves the branch only if it would be just as true on `main` without the branch, or if it needs a user decision. Review found that 'code the change did not touch' would still let the obelus-f864 case through, so the test is about cause rather than location. Decision-needing and rejected findings are held for the user code review rather than filed silently. Entrenched items are fixed, and the 'running unattended' reason is gone. The filing steps and the Follow-ups: line now allow only beans the rule lets out. The filing mechanics are unchanged.
