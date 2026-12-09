---
# obelus-yl34
title: Comments column for annotated documents
status: completed
type: epic
priority: normal
created_at: 2026-12-08T22:08:08Z
updated_at: 2026-12-09T12:44:50Z
---

**Goal:** Move a markdown document's comments out of the margin into a collapsible, resizable Comments column on the right, with the document always centred in its own pane.

**Spec:** docs/specs/2026-12-08-comments-column.md

**Testing seam:** obelus-app unit tests, the gpui integration tests under the crate's tests (comment_on_doc, markdown_doc, decide_session), and the ui-scenarios example rendered via the producing-ui-evidence skill.

## Summary of Changes

All three children landed: a markdown document's comments now live in a collapsible, resizable Comments column beside a centred document, each card showing what it is on.
