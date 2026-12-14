---
# obelus-xeik
title: Log a startup line and panics in obelus-app and obelusd
status: completed
type: task
priority: normal
created_at: 2026-12-02T13:11:39Z
updated_at: 2026-12-02T14:07:09Z
parent: obelus-255b
---

Neither obelus-app nor obelusd installs a panic hook. obelus-app is started by LaunchServices, so the default hook's stderr output is probably lost and a crash leaves nothing in `obelus-app.log`. Neither binary logs its version at startup, so a log does not say which build wrote it.

draftmux writes a start line with version and pid and logs panics (message, location, thread, backtrace) through a hook that touches no app state (draftmux `crates/draftmux/src/diagnostics.rs`). Log rotation is obelus-j0m8.

- [x] Both binaries log a startup line with version and pid
- [x] Both install a panic hook that logs through `tracing` and then calls the previous hook
- [x] Test that a panic reaches the log (see obelus-7hbz for the notifier's case)

## Summary of Changes

Each binary's `logging.rs` now installs a panic hook and logs a `starting` line (`package_version`, `pid`) as part of installing its logger, so no startup path can set up logging without them. The hook logs the panic payload, location, thread name and a forced backtrace at ERROR through `tracing`, then calls the previous hook. It reads only `PanicHookInfo` and the current thread. Each crate has a test that panics on a named thread and asserts the log line comes before the previous hook runs. The field is `package_version`, not bare `version`, to keep it apart from the protocol version.

The code is duplicated per binary, as `log_filter` already was. Consolidating it is obelus-vfsc. Logging the git revision, since the package version never changes between builds, is obelus-wr4y. A notifier panic in obelusd is now logged twice: once by the hook with the backtrace, and once by the notifier with the session id.
