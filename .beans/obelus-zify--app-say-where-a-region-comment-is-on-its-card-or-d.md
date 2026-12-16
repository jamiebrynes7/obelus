---
# obelus-zify
title: 'app: say where a region comment is on its card, or drop that from the spec'
status: completed
type: task
priority: normal
created_at: 2026-12-09T12:44:37Z
updated_at: 2026-12-16T11:59:14Z
---

Spawned by obelus-2vmt. The Comments column spec (docs/specs/2026-12-08-comments-column.md) says a region comment keeps its existing region location, but a placed image-region card shows no location line; its excerpt now names the image. Either show the region's location on the card or reword the spec. Same mismatch on main before obelus-2vmt.

- [x] Decide: show the region location, or reword the spec
- [x] Make code and spec agree

## Summary of Changes

The user chose to reword the spec instead of adding a location line to region cards. The Comments column spec's excerpt table now says a region comment card shows the image excerpt with no location line, because the outline in the lightbox already shows where the region is. No code changed.
