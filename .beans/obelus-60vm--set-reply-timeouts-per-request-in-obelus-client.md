---
# obelus-60vm
title: Set reply timeouts per request in obelus-client
status: todo
type: task
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-29T18:32:30Z
parent: obelus-255b
---

Every read uses a fixed 30s `REPLY_TIMEOUT`, so a held `wait` would fail after 30s.

## Acceptance criteria

- [ ] Ordinary requests keep a bounded reply timeout
- [ ] A request can be made with no timeout or a caller-chosen one (for `wait --timeout`)
- [ ] Test: a reply slower than the default timeout is still received when the request opts out
