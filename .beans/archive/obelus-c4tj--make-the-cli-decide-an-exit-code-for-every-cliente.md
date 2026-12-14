---
# obelus-c4tj
title: Make the CLI decide an exit code for every ClientError variant
status: scrapped
type: task
priority: low
created_at: 2026-12-02T09:23:56Z
updated_at: 2026-12-05T13:38:37Z
parent: obelus-255b
---

Follow-up from the obelus-7juh ontological review. `ClientError` now carries failures that happen before any daemon is involved (`RequestTooLarge`, `NoHome`) alongside daemon failures, and `From<ClientError> for Failure` (`crates/obelus/src/failure.rs`) picks the usage ones out with a hand-written list. A new variant silently becomes a daemon failure (exit 2).

Either replace the catch-all with an exhaustive match so a new variant forces a decision, or split `connect()`'s environment failure into its own error type so `ClientError` stays daemon-only.

- [ ] Adding a `ClientError` variant fails to compile until the CLI assigns it an exit code

## Reasons for Scrapping

Already delivered by obelus-1343 (commit 53b838c): `From<ClientError> for Failure` in `crates/obelus/src/failure.rs` names every `ClientError` variant and every `ErrorCode` under `RequestRejected`, with no wildcard arm, and neither enum is `#[non_exhaustive]`. A new `ClientError` variant already fails to compile until the CLI assigns it an exit code. The alternative of splitting `NoHome` out of `ClientError` was not needed to meet the acceptance item.
