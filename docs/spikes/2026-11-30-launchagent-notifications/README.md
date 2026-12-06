# Spike: a LaunchAgent `obelusd` inside the app bundle posting notifications

Throwaway harness behind the result recorded in the spec
(`docs/specs/2026-11-28-obelus.md`, Notifications). Run on a logged-in Mac; every step
that matters needs a person to allow the permission prompt and click banners.

- `notify.swift` — short-lived stand-in daemon: requests authorisation, posts once,
  lists delivered notifications, exits.
- `daemon.swift` — long-lived stand-in daemon: installs a click delegate, posts once,
  runs `dispatchMain` for ten minutes, logs clicks.
- `gui.swift` — `NSApplication` main executable: requests authorisation, posts once,
  logs clicks.
- `Info.plist`, `dev.obelus.spike3.plist` — bundle and LaunchAgent definitions.

Build and install (use the system toolchain, not the devShell's):

```sh
mkdir -p /tmp/obelus-spike
A="$HOME/Applications/ObelusSpike3.app"
mkdir -p "$A/Contents/MacOS"
env -i HOME="$HOME" PATH=/usr/bin:/bin swiftc -O daemon.swift -o "$A/Contents/MacOS/obelusd"
env -i HOME="$HOME" PATH=/usr/bin:/bin swiftc -O gui.swift -o "$A/Contents/MacOS/ObelusSpike"
cp Info.plist "$A/Contents/Info.plist"
codesign --force -s - -i dev.obelus.spike3 "$A/Contents/MacOS/obelusd"
codesign --force -s - "$A"
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$A"
sed "s#__HOME__#$HOME#" dev.obelus.spike3.plist > /tmp/obelus-spike/agent.plist
```

Run the daemon from the LaunchAgent, then read its log:

```sh
launchctl bootstrap "gui/$(id -u)" /tmp/obelus-spike/agent.plist
launchctl kickstart -k "gui/$(id -u)/dev.obelus.spike3"
cat /tmp/obelus-spike/agent.log /tmp/obelus-spike/gui.log
log show --last 5m --predicate 'process == "usernoted" AND eventMessage CONTAINS[c] "dev.obelus.spike3"'
```

Swap `notify.swift` in for `daemon.swift` to reproduce the short-lived poster. Leave out
`-i dev.obelus.spike3` to reproduce the signing-identifier rejection. Clean up with
`launchctl bootout "gui/$(id -u)/dev.obelus.spike3"`, `lsregister -u "$A"` and removing
the app from System Settings → Notifications.

To run from `/nix/store` instead (the second run), build the bundle as above but outside
`~/Applications`, then add it to the store and point the agent at the store path:

```sh
S="$(nix store add-path --name obelus-store-spike "$(dirname "$A")")/$(basename "$A")"
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$S"
sed "s#__HOME__/Applications/ObelusSpike3.app#$S#" dev.obelus.spike3.plist > /tmp/obelus-spike/agent.plist
```

Repeat with a changed `notify.swift` to get a new code hash at a new store path.
