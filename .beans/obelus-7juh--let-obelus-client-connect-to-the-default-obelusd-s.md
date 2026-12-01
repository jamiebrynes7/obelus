---
# obelus-7juh
title: Let obelus-client connect to the default obelusd socket itself
status: todo
type: task
priority: normal
created_at: 2026-12-01T11:54:49Z
updated_at: 2026-12-01T11:54:49Z
parent: obelus-255b
---

Follow-up from the obelus-p62k user code review. The CLI resolves `Home::from_env()` and passes its socket to `Client::connect(&socket)` (`crates/obelus/src/commands/socket.rs`, used by `submit` and `wait`). The suggestion: `Client::connect()` resolves the socket from the environment, and `Client::connect_to_path(&socket)` keeps the explicit form. obelus-app and the test harnesses use the explicit form, because the app resolves `Home` once for its logs as well.

- [ ] `Client::connect()` resolves `Home::from_env()`, and a `HomeError` becomes a `ClientError` variant that the CLI maps to a usage failure (exit 1)
- [ ] The current path-taking constructor becomes `Client::connect_to_path`, and callers are updated
- [ ] `crates/obelus/src/commands/socket.rs` is removed
