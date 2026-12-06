---
# obelus-878w
title: Release a staged session's attaching mark when an attach panics mid-write
status: todo
type: task
priority: deferred
created_at: 2026-12-06T16:43:06Z
updated_at: 2026-12-06T16:43:06Z
---

Raised in review of obelus-f864.

Store::prepare_attachment marks the name as attaching, and only Store::finish_attachment releases it. If PreparedAttachment::write panics inside Queue::attach's spawn_blocking, the mark is never released: the name stays BeingAttached, and a discard of the session waits forever, leaving its .staging-ob-* directory until the next daemon start.

- [ ] an attach that unwinds between prepare and finish still releases its mark (e.g. a guard in Queue::attach that finishes with an error on drop)
