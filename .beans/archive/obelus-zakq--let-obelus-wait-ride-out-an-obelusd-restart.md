---
# obelus-zakq
title: Let obelus wait ride out an obelusd restart
status: completed
type: task
priority: normal
created_at: 2026-12-02T13:11:39Z
updated_at: 2026-12-02T13:29:07Z
parent: obelus-255b
---

`obelus wait` exits 2 on the first poll that cannot connect (`crates/obelus/src/commands/wait.rs`). When obelusd restarts (crash, upgrade), launchd's KeepAlive brings it back within seconds, but the agent has already been told the daemon is unreachable and must re-run `wait`.

- [ ] While polling, keep retrying for a short grace period (a few seconds) when the connect fails with `NotFound` / `ConnectionRefused`, then exit 2 as today
- [ ] Respect `--timeout`: the grace period never extends the deadline
- [ ] Integration test: restart obelusd during a `wait`, and the wait still returns the decision
- [x] Update the spec's Error handling row for "Daemon dies while `obelus wait` is polling"

## Summary of Changes

`obelus wait` now retries a connect that finds no socket or is refused (`is_not_running`) every 250ms for a 5-second `RESTART_GRACE`, tracked by a `RestartGrace` that resets on each successful connect, so every outage gets its own grace. The grace ends at the earlier of the grace and the `--timeout` deadline; a timeout that passes during it exits 2. Integration tests cover riding out a restart, staying down past the grace, and a timeout shorter than the grace. The spec's `wait` paragraph and both affected Error handling rows are updated. The not-running test lives on `ClientError::is_not_running` in obelus-client, so obelus-rh9s's split of `Unreachable` only has to change its body.
