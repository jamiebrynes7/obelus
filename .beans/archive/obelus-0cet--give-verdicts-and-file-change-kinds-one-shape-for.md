---
# obelus-0cet
title: Give verdicts and file-change kinds one shape for category-to-status-colour
status: scrapped
type: task
priority: low
created_at: 2026-12-15T16:41:26Z
updated_at: 2026-12-15T16:47:05Z
parent: obelus-g0or
---

File-change kinds reach their status colours through free functions in `crates/obelus-app/src/ui/change_colors.rs`; verdicts go through a private `VerdictTone` enum projected in `ui/verdict.rs`. Two shapes for one idea, a domain category mapped to a palette status colour. Not broken; worth unifying if a third category needs status colours. Raised by the ontological review of obelus-tq68 as pre-existing.

## Reasons for Scrapping

Scrapped until there is an actual use case, such as a third category that needs status colours.
