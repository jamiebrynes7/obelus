---
# obelus-rh9s
title: Tell a sandbox-blocked connect apart from obelusd not running
status: todo
type: task
created_at: 2026-12-02T13:11:39Z
updated_at: 2026-12-02T13:11:39Z
parent: obelus-255b
---

`ClientError::Unreachable` (`crates/obelus-client/src/lib.rs`) reports every connect failure as "obelusd is not running". When an agent's shell sandbox blocks the Unix socket connection (e.g. EPERM under Claude Code's sandbox), that sends the agent to restart a daemon that is running fine.

draftmux treats only `NotFound` and `ConnectionRefused` as "not listening" and gives any other connect error a hint to run outside the sandbox (draftmux `crates/draftmux/src/ipc.rs:192-213`).

- [ ] Report "not running" only for `NotFound` / `ConnectionRefused`; give other connect errors a message naming the error and suggesting the shell sandbox
- [ ] Test both messages
