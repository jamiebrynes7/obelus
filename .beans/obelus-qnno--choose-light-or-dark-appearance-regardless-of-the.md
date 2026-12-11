---
# obelus-qnno
title: Choose light or dark appearance regardless of the system's
status: completed
type: feature
priority: normal
created_at: 2026-12-09T16:01:54Z
updated_at: 2026-12-11T12:07:15Z
parent: obelus-fww2
---

From dogfooding: the reviewer wants obelus-app in light mode while macOS is in dark mode. Config already has `Appearance::{System, Fixed(ThemeMode)}` and `theme::change_mode`, but `Config::new` always uses `Appearance::System` and only the ui-scenarios harness ever fixes it, so there is no way for the user to pick. Decide with the user where the choice lives (an app menu item that persists, a config file, a home-manager option) before building it.

## Decision (with the user)

Layered appearance: the in-app override wins over the Nix default, which wins over System.

- Nix default: `programs.obelus.appearance = "system" | "light" | "dark"` writes a read-only `config.json` (`{"appearance": "light"}`) into the obelus home.
- In-app override: View › Appearance › Use Default / System / Light / Dark. It applies live and is saved to an app-owned `preferences.json` in the obelus home, which never touches the Nix file. Use Default deletes the override.

## Todo

- [x] Read config.json and preferences.json at launch and resolve the appearance through the layers
- [x] View › Appearance menu that switches live and persists or clears the override
- [x] home-manager `programs.obelus.appearance` option writing config.json (and the module check covers it)
- [x] Document it in the spec

## Revision after the first user code review

The user asked to generalize this into a settings system that appearance is just one key in, with encapsulation. Consumers get, set, reset and observe typed settings without seeing the layers. The menus alone may see the configured value and whether one was chosen. The HM option became `programs.obelus.settings` (freeform JSON, with a typed `appearance`).

## Summary of Changes

obelus-app gains a typed settings system and uses it for appearance.

- `settings/`: `Settings` (a gpui Global) layers a chosen `preferences.json` over a configured `config.json` over each setting's default. Both files parse strictly into the typed `SettingsLayer` record. Consumers only get/set/reset a `Setting` and observe changes; the menu alone reads `configured`/`chosen`.
- `Appearance` is the first setting. A new menu bar adds View › Appearance (Use Default (X) / System / Light / Dark) plus the standard Hide/Quit/Minimize/Close items, and choices apply live.
- `json_file` is a generic, error-returning JSON read and atomic write. `Home` names `config_file`/`preferences_file`, and `create_owner_only_dir` moved to obelus-protocol.
- home-manager: `programs.obelus.settings.appearance` generates `config.json`, and the home is created 0700 before linking. The module check covers both.
- `Config` no longer carries an appearance; tests and ui-scenarios configure it through `config.json`. The spec gains a Settings section and lists the new files in the Store layout.
