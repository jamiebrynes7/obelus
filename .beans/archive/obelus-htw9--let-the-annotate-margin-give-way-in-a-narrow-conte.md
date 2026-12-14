---
# obelus-htw9
title: Let the annotate margin give way in a narrow content pane
status: scrapped
type: task
priority: low
created_at: 2026-12-05T16:24:42Z
updated_at: 2026-12-09T11:35:32Z
---

Follow-up from obelus-i85v. The annotate view's comment margin is a fixed 200–300 px column (35% of the row) beside the text column. In a narrow content pane (sidebar and contents column both open, small window) the text column can shrink to nearly nothing. Below some pane width the margin should give way, e.g. fold comments back beneath their block or cap the margin, so the text keeps a readable floor.

## Reasons for Scrapping

obelus-dgnl removed the annotate margin: comments now sit in a Comments column, and the document gets the rest of the width. How narrow the document pane may get is the Comments column spec's Known limits (docs/specs/2026-12-08-comments-column.md), not a margin to give way.
