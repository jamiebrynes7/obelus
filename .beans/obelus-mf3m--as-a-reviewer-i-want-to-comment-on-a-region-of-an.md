---
# obelus-mf3m
title: As a reviewer, I want to comment on a region of an image
status: draft
type: feature
created_at: 2026-11-30T23:56:13Z
updated_at: 2026-11-30T23:56:13Z
---

Raised while approving the UI evidence spec (docs/specs/2026-11-30-ui-evidence.md, epic obelus-2au4).

The UI acceptance pass uses plannotator because it renders local images in markdown and lets the reviewer select a region of an image and attach a note, returned to the agent as image name, pixel region and note. That is the image analogue of a line-range comment, and a natural thing for obelus to support: agents filing rendered UI (or diagrams, plots) for review.

Likely entry point: markdown doc sessions (obelus-hysz) rendering embedded images, with region comments as a new annotation anchor alongside line ranges. A standalone image subject could follow. Once it exists, the acceptance pass could file through obelus instead of plannotator.

Needs brainstorming before it is ready: annotation anchor shape in the protocol, how image bytes are snapshotted with the session, and selection UX in the app.
