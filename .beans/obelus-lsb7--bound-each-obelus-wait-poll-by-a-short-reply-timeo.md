---
# obelus-lsb7
title: Bound each obelus wait poll by a short reply timeout
status: todo
type: task
priority: normal
created_at: 2026-12-01T11:52:01Z
updated_at: 2026-12-01T11:52:10Z
parent: obelus-255b
---

Follow-up from obelus-p62k code review. Each `obelus wait` poll runs `Client::connect` and `decision` under obelus-client's 30s `DEFAULT_REPLY_TIMEOUT`. Against a daemon that accepts connections but never answers, `--timeout 0` can take about 60s (handshake plus request) before exiting 2. The spec (Protocol) expects every request to have a prompt reply under "the same short timeout".

- [ ] Give `decision` polls a short reply timeout of a few seconds, capped at the time left before the `--timeout` deadline
- [ ] Add a CLI test against a scripted daemon that accepts the connection and never replies, asserting exit 2 within the bound
