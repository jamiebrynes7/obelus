---
# obelus-iotm
title: Size all UI text from a fixed type scale
status: todo
type: task
created_at: 2026-12-11T16:27:34Z
updated_at: 2026-12-11T16:27:34Z
parent: obelus-g0or
---

## What to build

Every UI text size comes from a five-step scale: XS 11 (section labels, tags, badges, counts), SM 12 (secondary text and metadata), MD 13 (list, panel and menu body), LG 14 (titles and primary rows), XL 18 (headline figures and empty-state headings). Code views use 13. Icon sizes come from a matching small set (12 inline with XS/SM, 14 inline with body text, larger for empty states).

Today obelus-app sets 14 everywhere, so the file tree, diff file headers and sidebar read large. Go through `crates/obelus-app/src/ui/` and give each text its step.

## Acceptance criteria

- [ ] No UI text sets a pixel size directly; each uses a step of the scale.
- [ ] The file tree, diff file headers, sidebar rows and their metadata use MD/SM/XS as their roles suggest; titles stay LG.
- [ ] Diff and code text renders at 13.
- [ ] Before/after renders of the queue, a review and a document session in light and dark.
