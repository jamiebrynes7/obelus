---
# obelus-255b
title: obelus v1
status: todo
type: epic
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-28T16:51:57Z
---

**Goal:** A native macOS review queue (daemon, CLI, gpui app) where agents file markdown docs and code diffs for review, and collect the decision whenever they ask.

**Spec:** docs/specs/2026-11-28-obelus.md

**Testing seam:** `nix flake check` in this repo. It runs fmt, clippy and the Rust test suite: daemon and CLI integration tests against a real `obelusd` on a temp `OBELUS_HOME`, and gpui headless tests (`#[gpui::test]`, simulated input) for the app.

**Verification rule (overrides the spec's Testing seams, which said rendering is verified by hand):** every feature lands with committed, reproducible verification, run by `nix flake check` unless the feature says otherwise.

**Out of this epic:** the dotfiles change (flake input, enabling the module, switching `brainstorming`, `writing-plans` and `plannotator:user-code-review` to obelus). It gets its own spec and PR in dotfiles.
