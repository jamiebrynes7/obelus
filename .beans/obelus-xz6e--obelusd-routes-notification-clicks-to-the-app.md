---
# obelus-xz6e
title: obelusd routes notification clicks to the app
status: todo
type: task
priority: normal
created_at: 2026-11-30T12:45:31Z
updated_at: 2026-11-30T12:47:43Z
parent: obelus-255b
blocking:
    - obelus-2ngh
blocked_by:
    - obelus-0s34
---

Follow-up from spike obelus-b3a7 (spec: Notifications). macOS delivers a notification's click only to the process that posted it, so `obelusd` must handle clicks, not the GUI.

## Acceptance criteria

- [ ] `obelusd` installs a `UNUserNotificationCenter` delegate and services the main dispatch queue on its main thread, with the socket server off the main thread (today `main.rs` is `#[tokio::main]`)
- [ ] On a click, `obelusd` opens the `obelus://session/<id>` URL the notification carries
- [ ] Notifications carry the session's `obelus://session/<id>` URL in their `userInfo`
- [ ] `obelusd` removes its delivered notifications at startup, since clicks on an earlier instance's notifications go nowhere
- [ ] A test seam lets a fake click drive that path in daemon tests
- [ ] On a Mac, clicking a LaunchAgent-posted notification opens the app on that session (manual, recorded in the bean; the spike never exercised opening a URL from the daemon)
