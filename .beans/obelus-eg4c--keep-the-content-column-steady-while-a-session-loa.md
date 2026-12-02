---
# obelus-eg4c
title: Keep the content column steady while a session loads
status: todo
type: task
priority: low
created_at: 2026-12-02T14:19:28Z
updated_at: 2026-12-02T14:19:28Z
parent: obelus-255b
---

Follow-up from obelus-6zka. While a session is Loading or Unavailable, the content column now shows a one-row header holding only the sidebar toggle (header_without_summary); once loaded, the two-line session_header replaces it, so the content below shifts down on every open. Give the two the same height, or show the session's title from the queue summary while it loads.

## Acceptance
- [ ] Opening a session does not shift the content below the header once it finishes loading
