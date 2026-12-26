---
# obelus-a3zp
title: Name the Appearance menu's 'Use Default' for what it does
status: todo
type: task
priority: low
created_at: 2026-12-26T19:26:25Z
updated_at: 2026-12-26T19:26:25Z
---

Spotted in obelus-vq8q's ontological review, pre-existing. The Appearance menu's "Use Default (…)" item calls Settings::clear_choice, which returns to the configured value, not to Setting::default(). So "default" means both "configured, else built-in" and the built-in default (crates/obelus-app/src/app_menu.rs). Pick one meaning for the word in code and copy.

## Todo

- [ ] Decide the word for "the value before the reviewer chose one" and use it in the menu copy and code
