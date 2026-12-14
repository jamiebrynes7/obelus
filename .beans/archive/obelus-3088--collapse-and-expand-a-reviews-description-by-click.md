---
# obelus-3088
title: Collapse and expand a review's description by clicking its header
status: completed
type: feature
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T16:52:25Z
parent: obelus-255b
---

From the e2e pass. In diff mode, clicking the description's "Description" header should collapse/expand the description, not only its toggle. Clarified in user review: the header, not the markdown text below it.

## Summary of Changes

The "Description" header row of a review's description is now a click target with a pointer cursor that calls toggle_review_description, the same transition the chevron uses, so clicking it collapses or expands the description. The markdown text below is not a click target, so reading, links and any future selection are unaffected. The chevron stays as the keyboard path. Covered by two new tests in crates/obelus-app/tests/review_description.rs: the header toggles both ways, and clicking the text leaves the description shown.
