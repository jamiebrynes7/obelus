---
# obelus-ic0u
title: Disambiguate 'location' (where a comment sits) from 'located' (card highlighted from its block)
status: todo
type: task
created_at: 2026-12-09T18:05:53Z
updated_at: 2026-12-09T18:05:53Z
---

Found by the ontological review of obelus-78o4. In obelus-app, `location` / `LOCATION_ID` (ui/finished_annotation.rs, ui/annotation_card.rs) is the text label for where a comment sits (e.g. 'src/socket.rs · old lines 4–5'), while `located`, `toggle_located`, `LOCATED_FRAME_INSET` and the 'Located' aria label in ui/comments_column.rs mean a card highlighted from its block. Pick distinct words so one stem means one thing.
