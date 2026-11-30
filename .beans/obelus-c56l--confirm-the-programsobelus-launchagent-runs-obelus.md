---
# obelus-c56l
title: Confirm the programs.obelus LaunchAgent runs obelusd after login
status: todo
type: task
created_at: 2026-11-30T23:27:32Z
updated_at: 2026-11-30T23:27:32Z
---

Follow-up from obelus-j5fo, whose manual criterion was deferred here.

## Acceptance criteria

- [ ] Enabling programs.obelus in a throwaway home-manager config on a Mac gives an obelusd that is up after login (`launchctl print gui/$UID/org.nix-community.home.obelusd`, ~/Library/Logs/obelus/obelusd.log shows it listening)
