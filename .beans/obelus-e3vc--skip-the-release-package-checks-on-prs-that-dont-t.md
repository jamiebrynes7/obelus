---
# obelus-e3vc
title: Skip the release package checks on PRs that don't touch packaging
status: completed
type: task
priority: normal
created_at: 2026-12-04T16:35:48Z
updated_at: 2026-12-04T18:20:01Z
---

On a PR that only changes Rust code, the release build adds nothing over the dev-profile checks, yet it downloads the release deps archive and competes with the critical path (dev deps -> nextest -> tests) for the runner's three cores. Build, bundle-layout and home-manager-module only break on changes to flake.nix, flake.lock, nix/, icon.svg or a Cargo manifest/lock.

- [x] Always build every check but build, bundle-layout and home-manager-module first
- [x] Then run the full flake check on main, workflow_dispatch, and PRs touching packaging
- [x] Measure in CI

## Summary of Changes

CI builds every check but build, bundle-layout and home-manager-module first, then runs the full flake check only on main, workflow_dispatch, and PRs touching flake.nix, flake.lock, nix/, icon.svg or a Cargo manifest or lock.

Measured cold (deps built from scratch): built one after the other, the dev and release deps took 4m59s and 6m48s against 12m27s and 15m53s side by side; tests reported after ~8.5 min rather than ~17, and the whole run took 17.5 min rather than 19.3. Warm, a Rust-changing PR's job takes ~5 min (checks 3m47s), and the release step on main adds ~1 min.
