---
# obelus-bxv2
title: Ask held decisions before the user code review, not in its description
status: completed
type: task
priority: normal
created_at: 2026-12-09T16:10:43Z
updated_at: 2026-12-09T16:21:46Z
parent: obelus-fww2
---

From dogfooding: implementers put questions in the code review's Description ("Decisions (answer by number in the overall comment)") and then block when the user approves without answering them. The user wants questions asked before the code review stage; the review's description should only describe the change.

This is skill prose:
- task-implementer Step 7 and orchestrated-implementer Step 8 say to put every finding held at Step 6 in the review's description as a numbered decision.
- requesting-user-review says to number anything in the description that needs a decision (D1, D2, …) and, after the decision, to ask the user about any one left unanswered rather than act.

Todo:
- [x] task-implementer and orchestrated-implementer: settle every subagent finding before filing the code review — fix it here or file a follow-up, and ask with AskUserQuestion only when unsure (the option you would choose recommended); act on the answers, so the review shows the result
- [x] Their description of the review reports what was asked and decided but asks nothing
- [x] requesting-user-review: drop the numbered-decision convention and the 'ask about unanswered decisions' step; an approval is not blocked on the description

## Summary of Changes

- task-implementer and orchestrated-implementer Step 6 end with "Settle every finding before the user code review": each finding is fixed here, filed as a follow-up, or — when the agent is unsure (a user decision, or a finding it judges wrong) — asked with AskUserQuestion, recommending the option it would choose. Nothing is held for the code review.
- Their code review step's description reports what was asked and decided, and asks nothing. Follow-up filing and step cross-references follow the new flow; task-implementer also files follow-ups the code review asks for.
- requesting-user-review drops the numbered-decision (D1, D2…) convention and the 'ask about unanswered decisions' step: the description describes, it does not ask.
- task-orchestrator's concurrency note and the daily-driving spec match.
