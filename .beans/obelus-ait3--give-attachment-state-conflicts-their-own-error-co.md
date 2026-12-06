---
# obelus-ait3
title: Give attachment state conflicts their own error code instead of MalformedRequest
status: todo
type: task
priority: low
created_at: 2026-12-06T16:43:06Z
updated_at: 2026-12-06T16:43:06Z
---

Raised in review of obelus-f864.

obelusd's connection handler (crates/obelusd/src/connection/handler.rs, failure) maps every StoreError::Attachment to ErrorCode::MalformedRequest. That lumps genuinely malformed requests (Undeclared, Unusable) with state conflicts (AlreadyAttached, BeingAttached, NotAllAttached), so a client cannot tell a request it must fix from one it may retry.

- [ ] state conflicts on attachments reach the client under a code distinct from MalformedRequest
- [ ] a connection test pins the code for each AttachmentError variant
