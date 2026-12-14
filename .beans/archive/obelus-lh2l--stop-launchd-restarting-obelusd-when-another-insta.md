---
# obelus-lh2l
title: Stop launchd restarting obelusd when another instance holds the lock
status: completed
type: task
priority: low
created_at: 2026-11-30T20:36:56Z
updated_at: 2026-12-05T13:36:14Z
---

Follow-up from obelus-j5fo. programs.obelus runs obelusd with KeepAlive = true. When another obelusd (e.g. a dev cargo run against the default home) holds obelusd.lock, the LaunchAgent's obelusd exits with "already running" and launchd restarts it every ~10s, appending to ~/Library/Logs/obelus/obelusd.log indefinitely (see also obelus-j0m8).

## Acceptance criteria

- [x] Either KeepAlive = { SuccessfulExit = false; } with obelusd exiting 0 on a held lock, or the restart loop is accepted on purpose and recorded in the spec

## Summary of Changes

obelusd now exits 0, logging at info, when another instance holds the home's lock (StartError::AlreadyRunning); every other start failure still exits 1. The home-manager LaunchAgent uses KeepAlive = { SuccessfulExit = false; }, so launchd keeps restarting a crashed daemon but stops restarting one that yielded the home. The home-manager-module check pins the plist shape, a new binary-level test (crates/obelusd/tests/process.rs) pins the exit status, and the spec records the behaviour, including that the agent stays down until the next login or a launchctl kickstart once it has yielded.
