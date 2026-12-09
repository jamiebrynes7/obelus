---
# obelus-qnno
title: Choose light or dark appearance regardless of the system's
status: todo
type: feature
created_at: 2026-12-09T16:01:54Z
updated_at: 2026-12-09T16:01:54Z
parent: obelus-fww2
---

From dogfooding: the reviewer wants obelus-app in light mode while macOS is in dark mode. Config already has `Appearance::{System, Fixed(ThemeMode)}` and `theme::change_mode`, but `Config::new` always uses `Appearance::System` and only the ui-scenarios harness ever fixes it, so there is no way for the user to pick. Decide with the user where the choice lives (an app menu item that persists, a config file, a home-manager option) before building it.
