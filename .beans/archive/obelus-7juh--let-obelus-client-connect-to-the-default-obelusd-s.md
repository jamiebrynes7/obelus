---
# obelus-7juh
title: Let obelus-client connect to the default obelusd socket itself
status: completed
type: task
priority: normal
created_at: 2026-12-01T11:54:49Z
updated_at: 2026-12-02T09:48:13Z
parent: obelus-255b
---

Follow-up from the obelus-p62k user code review. The CLI resolves `Home::from_env()` and passes its socket to `Client::connect(&socket)` (`crates/obelus/src/commands/socket.rs`, used by `submit` and `wait`). The suggestion: `Client::connect()` resolves the socket from the environment, and `Client::connect_to_path(&socket)` keeps the explicit form. obelus-app and the test harnesses use the explicit form, because the app resolves `Home` once for its logs as well.

- [x] `Client::connect()` resolves `Home::from_env()`, and a `HomeError` becomes a `ClientError` variant that the CLI maps to a usage failure (exit 1)
- [x] The current path-taking constructor becomes `Client::connect_to_path`, and callers are updated
- [x] `crates/obelus/src/commands/socket.rs` is removed

## Summary of Changes

`Client::connect()` resolves the obelusd socket from `Home::from_env()`; a `HomeError` surfaces as `ClientError::NoHome`, which the CLI maps to a usage failure (exit 1). At user review the constructors became `connect()` plus `connect_with_options(ConnectOptions)`: `ConnectOptions::default()` means the environment's socket and the 30s reply bound, `.socket(path)` names a socket explicitly (obelus-app and the test harnesses), and `.default_reply_timeout(d)` sets the bound (`obelus wait`, per poll). `crates/obelus/src/commands/socket.rs` is gone. CLI tests pin exit 1 for `annotate` and `wait` with neither `OBELUS_HOME` nor `HOME` set, and the spec's error table gains that row.
