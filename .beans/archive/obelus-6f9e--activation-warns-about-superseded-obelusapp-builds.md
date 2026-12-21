---
# obelus-6f9e
title: Activation warns about superseded Obelus.app builds that are not registered
status: completed
type: bug
priority: normal
created_at: 2026-12-16T12:17:23Z
updated_at: 2026-12-16T12:22:23Z
---

The home-manager activation sweep runs `lsregister -u` on every superseded store Obelus.app. Builds that an earlier switch already unregistered fail with -10814 (kLSApplicationNotFoundErr), so every switch prints one warning per old build still in the store.

- [x] Treat -10814 as already unregistered; include lsregister output in genuine failure warnings
- [x] Update the home-manager-module check

## Summary of Changes

The activation sweep in `nix/home-manager.nix` captures `lsregister -u` output and stays quiet when it reports -10814, now held in the `kLSApplicationNotFoundErr` binding. Any other failure still warns, and the warning now includes lsregister's output. The home-manager-module check matches the new fragments in order.
