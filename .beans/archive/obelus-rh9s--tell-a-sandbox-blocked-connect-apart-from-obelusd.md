---
# obelus-rh9s
title: Tell a sandbox-blocked connect apart from obelusd not running
status: completed
type: task
priority: normal
created_at: 2026-12-02T13:11:39Z
updated_at: 2026-12-02T13:53:57Z
parent: obelus-255b
---

`ClientError::Unreachable` (`crates/obelus-client/src/lib.rs`) reports every connect failure as "obelusd is not running". When an agent's shell sandbox blocks the Unix socket connection (e.g. EPERM under Claude Code's sandbox), that sends the agent to restart a daemon that is running fine.

draftmux treats only `NotFound` and `ConnectionRefused` as "not listening" and gives any other connect error a hint to run outside the sandbox (draftmux `crates/draftmux/src/ipc.rs:192-213`).

- [x] Report "not running" only for `NotFound` / `ConnectionRefused`; give other connect errors a message naming the error and suggesting the shell sandbox
- [x] Test both messages

## Summary of Changes

`ClientError::Unreachable` now words its message from the same predicate `is_not_running` uses (`means_not_listening`: NotFound / ConnectionRefused). Those still read "obelusd is not running (socket …)"; any other connect error reads "cannot connect to obelusd (socket …): <os error>; a sandbox may be denying access to the socket". The hint is reader-neutral because the GUI shows the same text in its disconnected state. Unit tests pin both messages; the spec's error-handling table gains a row for the new case.
