---
# obelus-zakq
title: Let obelus wait ride out an obelusd restart
status: todo
type: task
created_at: 2026-12-02T13:11:39Z
updated_at: 2026-12-02T13:11:39Z
parent: obelus-255b
---

`obelus wait` exits 2 on the first poll that cannot connect (`crates/obelus/src/commands/wait.rs`). When obelusd restarts (crash, upgrade), launchd's KeepAlive brings it back within seconds, but the agent has already been told the daemon is unreachable and must re-run `wait`.

- [ ] While polling, keep retrying for a short grace period (a few seconds) when the connect fails with `NotFound` / `ConnectionRefused`, then exit 2 as today
- [ ] Respect `--timeout`: the grace period never extends the deadline
- [ ] Integration test: restart obelusd during a `wait`, and the wait still returns the decision
- [ ] Update the spec's Error handling row for "Daemon dies while `obelus wait` is polling"
