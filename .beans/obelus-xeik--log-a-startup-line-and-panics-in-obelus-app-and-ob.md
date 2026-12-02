---
# obelus-xeik
title: Log a startup line and panics in obelus-app and obelusd
status: todo
type: task
created_at: 2026-12-02T13:11:39Z
updated_at: 2026-12-02T13:11:39Z
parent: obelus-255b
---

Neither obelus-app nor obelusd installs a panic hook. obelus-app is started by LaunchServices, so the default hook's stderr output is probably lost and a crash leaves nothing in `obelus-app.log`. Neither binary logs its version at startup, so a log does not say which build wrote it.

draftmux writes a start line with version and pid and logs panics (message, location, thread, backtrace) through a hook that touches no app state (draftmux `crates/draftmux/src/diagnostics.rs`). Log rotation is obelus-j0m8.

- [ ] Both binaries log a startup line with version and pid
- [ ] Both install a panic hook that logs through `tracing` and then calls the previous hook
- [ ] Test that a panic reaches the log (see obelus-7hbz for the notifier's case)
