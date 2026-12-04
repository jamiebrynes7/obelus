---
# obelus-e3vc
title: Skip the release package checks on PRs that don't touch packaging
status: in-progress
type: task
priority: normal
created_at: 2026-12-04T16:35:48Z
updated_at: 2026-12-04T17:46:31Z
---

On a PR that only changes Rust code, the release build adds nothing over the dev-profile checks, yet it downloads the release deps archive and competes with the critical path (dev deps -> nextest -> tests) for the runner's three cores. Build, bundle-layout and home-manager-module only break on changes to flake.nix, flake.lock, nix/, icon.svg or a Cargo manifest/lock.

- [x] Always build every check but build, bundle-layout and home-manager-module first
- [x] Then run the full flake check on main, workflow_dispatch, and PRs touching packaging
- [ ] Measure in CI
