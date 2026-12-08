---
# obelus-juhy
title: State whether a find query may span lines
status: todo
type: task
priority: low
created_at: 2026-12-08T21:22:43Z
updated_at: 2026-12-08T21:22:43Z
---

Spawned by obelus-pri1 (ontology review, pre-existing). ReviewDiff matches a FindQuery within one source line (ui/diff.rs find), while ShownDoc matches within a whole rendered text block (ui/shown_doc.rs find), so a query containing a line break can match in a doc but never in a diff. obelus-pri1 sided with one-line queries (the find input is single-line; multi-line selections do not prefill). Decide and encode the rule in one place, e.g. in FindQuery, so both Findables agree.
