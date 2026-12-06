---
# obelus-f864
title: Keep a staged session from being discarded or committed while an attach writes into it
status: completed
type: task
priority: low
created_at: 2026-12-06T13:16:30Z
updated_at: 2026-12-06T16:43:12Z
parent: obelus-mf3m
---

Raised in review of obelus-w7pp.

Queue::attach now writes the attachment bytes outside the store lock (prepare_attachment, PreparedAttachment::write, record_attachment). That is safe today only because the connection layer drives one staged session from one connection, one request at a time, and discards it only after the conversation ends. Nothing in the store states this.

If a future caller breaks it (two tasks attaching to one staged session, or discarding on a timer), discard_staged can overlap a write in flight. create_new may then succeed in a directory remove_dir_all has already walked, leaving a .staging-ob-* directory until the next daemon start.

- [x] a staged session with an attach in flight cannot be discarded or committed underneath it (e.g. an attaching mark taken in prepare_attachment)
- [x] a test interleaves prepare_attachment, discard_staged, write and record_attachment and pins the outcome

## Summary of Changes

The store now owns the rule that a staged session's attach in flight cannot be discarded or committed underneath it.

- StagedSession tracks the names being attached; prepare_attachment takes the mark and refuses a name already in flight with the new AttachmentError::BeingAttached.
- PreparedAttachment::write returns an AttachmentWrite carrying its result, and finish_attachment (replacing record_attachment) always releases the mark, success or failure.
- discard_staged on a session with attaches in flight marks it to be discarded when the last one finishes; until then it reads as UnknownSession to prepare_attachment and commit (live_staged helpers), and the finishing attach answers UnknownSession.
- commit refuses a session with a name in flight with BeingAttached.
- The AlreadyExists-on-write mapping is gone: the mark now decides a race between two attaches of one name.
- Queue tests interleave prepare, discard, write and finish (one and two in-flight attaches), pin commit during an attach, and check a failed write releases its mark.

Follow-ups: obelus-ait3 (attachment state conflicts get their own error code), obelus-878w (release the mark if an attach panics mid-write).
