---
# obelus-mw8a
title: Lint obelusd with the test-support feature off
status: todo
type: task
priority: low
created_at: 2026-11-29T14:05:33Z
updated_at: 2026-11-29T14:05:33Z
parent: obelus-255b
---

obelusd enables its own test-support feature through a self dev-dependency, so clippy --all-targets and nix flake check only ever lint the obelusd lib with the feature on. A warning that only appears with it off (e.g. a store helper used only by test_support) would go unnoticed. Add a check that runs `cargo clippy -p obelusd --lib -- -D warnings` (no tests, feature off). From code review of obelus-qrus.
