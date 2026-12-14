---
# obelus-oubk
title: Bound request line length in obelusd
status: completed
type: task
priority: low
created_at: 2026-11-29T12:17:56Z
updated_at: 2026-11-29T13:55:49Z
parent: obelus-255b
---

serve_connection reads lines with no cap, so a newline-free stream grows memory without bound, and a non-UTF-8 line drops the connection without a {"type":"error"} reply. Cap line length (answer Response::Error) and reply to undecodable lines. From code review of obelus-c3u2.

## Decisions

- One request (an NDJSON line, excluding the newline) is capped at 16 MiB, shared as `MAX_REQUEST_BYTES` in obelus-protocol. Responses are not capped. This also caps the largest document or diff that can be filed.
- The CLI checks the cap before sending; filing something over it exits 1 with nothing filed.

## Summary of Changes

obelusd reads each line through a bounded reader (message_reader.rs): requests are capped at MAX_REQUEST_BYTES (16 MiB, obelus-protocol) and the hello at 1 KiB, so a newline-free stream can no longer grow memory without bound. An over-limit line gets an error reply and the connection closes; a non-UTF-8 line gets an error reply and the connection stays usable. The CLI checks the encoded request against the cap before sending (ClientError::RequestTooLarge), which Failure maps to a usage error (exit 1, nothing filed). Responses are uncapped; the spec's Protocol section states the rule. Raw-socket tests now carry a read timeout.
