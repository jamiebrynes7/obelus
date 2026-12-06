---
# obelus-ga45
title: Harden loading a doc's images
status: todo
type: task
priority: low
created_at: 2026-12-06T08:05:45Z
updated_at: 2026-12-06T08:05:45Z
---

Spawned by obelus-5h5x code review suggestions, deferred:

- [ ] Fetch a doc's images over one connection or with a concurrency cap; today each image opens its own thread and socket connection
- [ ] Retry an image whose fetch failed while obelusd reconnected; today it stays unavailable until the session is reopened
- [ ] Share the drawn-image test ids (`image-loading`, `image-decoding`, `image-shown`, `image-unavailable`) through `test_support` rather than repeating string literals across the UI, tests and scenarios
- [ ] Give an image with empty alt text a fallback label when it is shown as text or as unavailable
- [ ] Test that switching sessions while a doc's images load fetches only the shown session's images
