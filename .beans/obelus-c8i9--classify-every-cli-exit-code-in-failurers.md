---
# obelus-c8i9
title: Classify every CLI exit code in failure.rs
status: draft
type: task
priority: low
created_at: 2026-12-06T00:00:41Z
updated_at: 2026-12-06T00:00:41Z
parent: obelus-mf3m
---

Raised by the ontological review of obelus-3zeb (an Entrenched finding).

`malformed_request` means both 'the client sent a bad message' and 'the user's content is unusable'. Failure::from classes it as a daemon failure (exit 2). obelus-3zeb added a per-request override in commands/submit.rs (refused_attachment), so an attach the daemon refuses exits 1, as the spec requires. The rule for which wire code means 'your input' is now split between failure.rs and submit.rs.

Options: (a) a new error code for refused content, mapped to Usage (a spec change); (b) keep the override but move it into failure.rs, e.g. a Failure::refused_content constructor; (c) leave it.
