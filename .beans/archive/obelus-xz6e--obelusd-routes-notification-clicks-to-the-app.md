---
# obelus-xz6e
title: obelusd routes notification clicks to the app
status: completed
type: task
priority: normal
created_at: 2026-11-30T12:45:31Z
updated_at: 2026-12-08T21:22:15Z
parent: obelus-255b
blocking:
    - obelus-2ngh
blocked_by:
    - obelus-0s34
---

Follow-up from spike obelus-b3a7 (spec: Notifications). macOS delivers a notification's click only to the process that posted it, so `obelusd` must handle clicks, not the GUI.

## Acceptance criteria

- [x] `obelusd` installs a `UNUserNotificationCenter` delegate and services the main dispatch queue on its main thread, with the socket server off the main thread (today `main.rs` is `#[tokio::main]`)
- [x] On a click, `obelusd` opens the `obelus://session/<id>` URL the notification carries
- [x] Notifications carry the session's `obelus://session/<id>` URL in their `userInfo`
- [x] `obelusd` removes its delivered notifications at startup, since clicks on an earlier instance's notifications go nowhere
- [x] A test seam lets a fake click drive that path in daemon tests
- [x] On a Mac, clicking a LaunchAgent-posted notification opens the app on that session (manual, recorded in the bean; the spike never exercised opening a URL from the daemon)

## Summary of Changes

- `SessionUrl` (obelus-protocol) is the one place that writes and parses `obelus://session/<id>`, reusing `SessionId`'s validation.
- Banners carry their session's URL under the `url` key of `userInfo`.
- `NotificationCenterNotifier` is renamed `NotificationCenter` (ontology review): it posts, removes delivered notifications, and routes clicks. `route_clicks_to` installs a `ClickRouter` delegate (objc2 `define_class!`) whose click callback hands the URL to a `SessionOpener`; only the default (click) action opens anything. `WorkspaceSessionOpener` opens it with `NSWorkspace`.
- `main.rs` is no longer `#[tokio::main]`: it starts the daemon in a tokio runtime, then clears delivered notifications and installs the delegate (only after claiming the home, so a second instance never clears the first's banners), runs the socket server on a `serve` thread that exits the process if it panics, and parks the main thread in `dispatch_main`.
- Test seam: `route_click` takes the response's action, the notification content and a `SessionOpener`; unit tests drive it with real `UNNotificationContent` built by `Banner`, and check the delegate answers the centre's click selector.
- `scripts/smoke/notifications.sh --click` sets launchd's `OBELUS_HOME` (restoring it afterwards), waits for a person to click and the daemon to log the opened URL.

## Manual confirmation (2026-12-08, macOS 27.2.1)

`scripts/smoke/notifications.sh --click`: the user clicked the LaunchAgent-run obelusd's banner, obelusd logged `opened a session url session=ob-0l9wpj`, and Obelus.app from the same build launched on that session. A first attempt reached a stale registered build (protocol mismatch) until four stale `/nix/store` bundles were unregistered; filed as obelus-gvef.

Follow-ups: obelus-nkbm (smoke script depends on log wording), obelus-gvef (scheme bound to stale bundles).
