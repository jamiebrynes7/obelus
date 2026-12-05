---
# obelus-xbyp
title: Verify obelusd's LaunchAgent comes back up after a home-manager switch
status: todo
type: task
priority: low
created_at: 2026-12-05T13:36:14Z
updated_at: 2026-12-05T13:36:14Z
---

Follow-up from obelus-lh2l. With KeepAlive = { SuccessfulExit = false; }, an obelusd that finds the home's lock held exits 0 and launchd leaves it down. If home-manager's agent reload can start the new obelusd before the old one has exited and released obelusd.lock, every upgrade that changes the obelusd store path leaves no daemon running until the next login.

## Acceptance criteria

- [ ] Run a home-manager switch that changes the obelusd store path and confirm with `launchctl print gui/$UID/org.nix-community.home.obelusd` that the agent is running afterwards
- [ ] If the race is real, make the new instance wait briefly for the lock before yielding, or otherwise keep the agent up across a switch
