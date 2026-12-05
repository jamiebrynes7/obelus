---
# obelus-mbdm
title: Place the find bar below the review description
status: completed
type: task
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T17:10:59Z
parent: obelus-255b
---

From the e2e pass. In diff mode the find bar should sit below the description, not above it.

## Summary of Changes

In a review, the find bar now sits between the Description panel and the diff, directly above the content it searches. Docs, reviews without a description and the loading/unavailable states keep it under the header. `content_pane` takes the find bar, and each arm places it explicitly. Two gpui tests check the order by bounds (review with description; annotate doc), the new UI scenario `review-description-find` renders it, and the spec's Description and Find bar passages describe the new layout.
