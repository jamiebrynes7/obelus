---
# obelus-qqsc
title: Log through tracing in obelusd and obelus-app
status: completed
type: task
priority: normal
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-30T11:08:13Z
parent: obelus-255b
---

Replace `eprintln!` with `tracing` so log lines carry timestamps and levels.

## What to build

- Add `tracing` and `tracing-subscriber` (env-filter) to workspace dependencies.
- `OBELUS_LOG` sets the filter (default `info`), read in main only.
- obelusd logs to stderr (launchd/home-manager redirects to `~/Library/Logs/obelus/obelusd.log`).
- obelus-app logs to `~/Library/Logs/obelus/obelus-app.log` (no useful stderr when launched from the Dock).

## Acceptance criteria

- [x] No `eprintln!` left in obelusd or obelus-app library code
- [x] `OBELUS_LOG=debug` raises verbosity in both
- [x] The CLI keeps writing its user-facing errors to stderr as today

## Summary of Changes

- Added `tracing` and `tracing-subscriber` (env-filter) as workspace dependencies. Every `eprintln!` in obelusd and obelus-app is now a structured `tracing` event. obelus-app also logs when it subscribes to obelusd and when it loses the connection.
- Each binary builds its own `OBELUS_LOG` filter in main, defaulting to `info`. ANSI colour is only used when stderr is a terminal.
- obelusd logs to stderr. obelus-app appends to `obelus-app.log` in the log directory and falls back to stderr if it cannot open the file.
- `Home` (obelus-protocol) now owns the log directory: `~/Library/Logs/obelus` by default, `<OBELUS_HOME>/logs` under an override, so a second instance never shares a log file. The spec gains a Logging section.
- The CLI is unchanged.
- Follow-up: obelus-j0m8 (log file growth).
