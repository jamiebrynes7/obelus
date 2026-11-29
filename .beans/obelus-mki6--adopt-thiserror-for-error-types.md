---
# obelus-mki6
title: Adopt thiserror for error types
status: todo
type: task
priority: low
created_at: 2026-11-29T12:17:56Z
updated_at: 2026-11-29T12:17:56Z
parent: obelus-255b
---

Six hand-written error types (StartError, ClientError, Failure, HomeError, InvalidSessionId, InvalidTitle, VersionMismatch) carry boilerplate Display/source impls. Raised in user review of obelus-c3u2. Replace with thiserror derives; behaviour and messages unchanged.
