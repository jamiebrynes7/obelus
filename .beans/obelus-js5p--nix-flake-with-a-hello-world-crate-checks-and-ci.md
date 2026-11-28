---
# obelus-js5p
title: Nix flake with a hello-world crate, checks and CI
status: completed
type: task
priority: normal
created_at: 2026-11-28T20:07:53Z
updated_at: 2026-11-28T20:10:43Z
---

Set up the Rust build the way dotfiles does (crane + rust-overlay, Cargo workspace under crates/*) with a hello-world binary as the test case.

- [x] Cargo workspace + hello-world crate
- [x] flake.nix: package, devShell, checks (build, test, fmt, clippy)
- [x] .envrc / .gitignore
- [x] GitHub Actions CI running nix flake check
- [x] CLAUDE.md commands section

## Summary of Changes

Cargo workspace (`crates/*`, edition 2024) with a hello-world `obelus` binary and one unit test. `flake.nix` copies the dotfiles crane + rust-overlay setup: a bare build toolchain, a devShell toolchain with rust-src/rust-analyzer, and shared `cargoArtifacts`. It is aarch64-darwin only. Checks: `build`, `rust-test` (nextest), `rust-fmt`, `rust-clippy` (-D warnings), `nixfmt`. CI runs `nix flake check` on macos-latest as the `flake-check` job. CLAUDE.md gained Commands and Layout sections.
