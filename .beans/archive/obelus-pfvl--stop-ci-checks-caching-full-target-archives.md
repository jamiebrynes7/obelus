---
# obelus-pfvl
title: Stop CI checks caching full target archives
status: completed
type: bug
priority: normal
created_at: 2026-12-01T09:37:45Z
updated_at: 2026-12-01T09:38:52Z
---

rust-test (cargoNextest) and rust-clippy (cargoClippy) default to doInstallCargoArtifacts = true. On Darwin crane always archives the full target dir (~642 MiB zstd), and niks3 pushes it on every main push that touches crates/. Nothing consumes these outputs.

- [x] Set doInstallCargoArtifacts = false on rust-test and rust-clippy
- [x] Validate with nix flake check

## Summary of Changes

Set doInstallCargoArtifacts = false on the rust-test and rust-clippy checks. Their outputs are now empty directories instead of ~642 MiB target.tar.zst archives; cache hits by derivation hash are unaffected.
