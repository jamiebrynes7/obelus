---
# obelus-vbed
title: Shape the client-side deadline for wait --timeout
status: scrapped
type: task
priority: normal
created_at: 2026-11-30T09:24:29Z
updated_at: 2026-12-01T11:15:00Z
parent: obelus-255b
blocking:
    - obelus-p62k
---

Follow-up from obelus-60vm review. obelus-60vm made reply timeouts per request (private `ReplyTimeout { After(Duration), Never }` and `Client::request_within` in obelus-client). Before `wait --timeout` builds on it, settle:

- [ ] Distinguish "the agent's wait deadline passed" (spec: print pending, exit 3) from "obelusd did not reply" (`ClientError::TimedOut`, exit 2); e.g. the client's `wait` returns its own decided/pending outcome instead of overloading `TimedOut`
- [ ] `ReplyTimeout::After(Duration::ZERO)` makes `set_read_timeout` fail with InvalidInput, surfacing as a misleading `Connection` error; make zero unrepresentable or handle it (`wait --timeout 0`)
- [ ] SO_RCVTIMEO bounds each read, not the whole reply; decide whether wait needs a wall-clock deadline
- [ ] After a `TimedOut`, the late reply is still in flight and would be read as the next request's reply; consume or invalidate the `Client` on timeout

## Reasons for Scrapping

`obelus wait` now polls a cheap `decision` request instead of holding a `wait` request open (spec and obelus-p62k updated). With no long-held reply, each of the four questions dissolves: the `--timeout` deadline is a wall-clock `Instant` checked by the CLI's poll loop, so it never overloads `ClientError::TimedOut`; `--timeout 0` asks once and never sets a zero read timeout; every read is an ordinary prompt reply under the default bound; and no late reply lingers, since each poll uses a fresh one-shot connection.
