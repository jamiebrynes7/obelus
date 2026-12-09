---
# obelus-bxv2
title: Ask held decisions before the user code review, not in its description
status: todo
type: task
created_at: 2026-12-09T16:10:43Z
updated_at: 2026-12-09T16:10:43Z
parent: obelus-fww2
---

From dogfooding: implementers put questions in the code review's Description ("Decisions (answer by number in the overall comment)") and then block when the user approves without answering them. The user wants questions asked before the code review stage; the review's description should only describe the change.

This is skill prose:
- task-implementer Step 7 and orchestrated-implementer Step 8 say to put every finding held at Step 6 in the review's description as a numbered decision.
- requesting-user-review says to number anything in the description that needs a decision (D1, D2, …) and, after the decision, to ask the user about any one left unanswered rather than act.

Todo:
- [ ] task-implementer and orchestrated-implementer: ask the user about held findings (AskUserQuestion, with the fix you would make here as the recommended option) once the subagent review is done and before filing the code review; act on the answers, so the review shows the result
- [ ] Their description of the review reports what was decided (and rejected findings with reasons) but asks nothing
- [ ] requesting-user-review: drop the numbered-decision convention and the 'ask about unanswered decisions' step; an approval is not blocked on the description
