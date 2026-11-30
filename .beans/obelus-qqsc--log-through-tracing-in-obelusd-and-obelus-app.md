---
# obelus-qqsc
title: Log through tracing in obelusd and obelus-app
status: todo
type: task
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-29T18:32:30Z
parent: obelus-255b
---

Replace `eprintln!` with `tracing` so log lines carry timestamps and levels.

## What to build

- Add `tracing` and `tracing-subscriber` (env-filter) to workspace dependencies.
- `OBELUS_LOG` sets the filter (default `info`), read in main only.
- obelusd logs to stderr (launchd/home-manager redirects to `~/Library/Logs/obelus/obelusd.log`).
- obelus-app logs to `~/Library/Logs/obelus/obelus-app.log` (no useful stderr when launched from the Dock).

## Acceptance criteria

- [ ] No `eprintln!` left in obelusd or obelus-app library code
- [ ] `OBELUS_LOG=debug` raises verbosity in both
- [ ] The CLI keeps writing its user-facing errors to stderr as today
