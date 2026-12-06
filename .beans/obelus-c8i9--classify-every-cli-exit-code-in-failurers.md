---
# obelus-c8i9
title: Classify every CLI exit code in failure.rs
status: completed
type: task
priority: low
created_at: 2026-12-06T00:00:41Z
updated_at: 2026-12-06T17:08:03Z
parent: obelus-mf3m
---

Raised by the ontological review of obelus-3zeb (an Entrenched finding).

`malformed_request` means both 'the client sent a bad message' and 'the user's content is unusable'. Failure::from classes it as a daemon failure (exit 2). obelus-3zeb added a per-request override in commands/submit.rs (refused_attachment), so an attach the daemon refuses exits 1, as the spec requires. The rule for which wire code means 'your input' is now split between failure.rs and submit.rs.

Options: (a) a new error code for refused content, mapped to Usage (a spec change); (b) keep the override but move it into failure.rs, e.g. a Failure::refused_content constructor; (c) leave it.

## Decision

Option (a): a new wire error code for content the daemon refuses, mapped to Usage (exit 1) in failure.rs; this bumps the protocol version. The refused_attachment override in submit.rs goes away.

## Summary of Changes

Added the wire error code `unusable_content` (ErrorCode::UnusableContent) and bumped the protocol to version 5. It means the request was well formed but content the user supplied in it is not usable. obelusd now sends it for an attachment that is not a usable image and for a blank review description. Every other refusal stays `malformed_request`, and the daemon's AttachmentError match is exhaustive so a new variant has to be classified. The CLI's Failure::from maps it to Usage (exit 1), and the refused_attachment override in commands/submit.rs is gone, so failure.rs alone classifies every wire code. Both specs now define the line between the two codes.

The code is named for content rather than attachments because the ontological review showed that an attachment-only code would leave the blank description, also user content, on the wrong side of the definition.

Because that message now reaches the user as a usage error, AttachmentKind displays as its wire name, so a refusal reads `is not a usable image` rather than the Debug form `Image` (done here at review time instead of as a follow-up).
