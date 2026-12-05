---
# obelus-302v
title: As a reviewer, I want to anchor a doc comment to a table cell or a nested list item
status: todo
type: feature
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T15:24:22Z
parent: obelus-255b
---

From the e2e pass on the 5191c77 release build. Doc comments anchor to whole blocks today, which is too coarse for tables and nested lists. This likely extends the doc anchor in the protocol, so settle the anchor shape once for both children.
