---
# obelus-c56l
title: Confirm the programs.obelus LaunchAgent runs obelusd after login
status: completed
type: task
priority: normal
created_at: 2026-11-30T23:27:32Z
updated_at: 2026-12-16T14:42:51Z
---

Follow-up from obelus-j5fo, whose manual criterion was deferred here.

## Acceptance criteria

- [x] Enabling programs.obelus in a throwaway home-manager config on a Mac gives an obelusd that is up after login (`launchctl print gui/$UID/org.nix-community.home.obelusd`, ~/Library/Logs/obelus/obelusd.log shows it listening)

## Summary of Changes

Verified against the user's real home-manager config, which already enables programs.obelus, rather than a throwaway one. No code changed.

- `launchctl print gui/501/org.nix-community.home.obelusd` shows state = running, pid 21497, running the nix-store obelusd with stdout/stderr to ~/Library/Logs/obelus/obelusd.log.
- obelusd.log has `starting` then `listening socket=.../obelusd.sock` at 2026-12-16T12:13:29Z, and the daemon has served sessions since.

Caveat: the Mac last booted and logged in on 2026-11-12, before obelus was installed. Every daemon start in the log (Dec 9, Dec 11, Dec 16) lines up with a home-manager activation that loaded the agent with RunAtLoad, not with a fresh login. The user accepted this evidence without a logout/login cycle.
