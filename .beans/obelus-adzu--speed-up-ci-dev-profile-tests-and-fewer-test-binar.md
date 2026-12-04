---
# obelus-adzu
title: 'Speed up CI: dev-profile checks and smaller deps archives'
status: in-progress
type: task
priority: normal
created_at: 2026-12-03T22:27:08Z
updated_at: 2026-12-04T17:21:31Z
blocking:
    - obelus-e3vc
---

CI's nix flake check spends ~2m25s compiling nextest in release (crane's default profile) and links 18 test binaries. Build rust-test/rust-clippy in a dev profile with their own deps artifact, keep release for the package, and keep both deps archives small enough that the extra download does not eat the gain.

- [x] Measure baseline (rust-test, rust-clippy, build rebuild times)
- [x] Dev profile (no debuginfo) for rust-test and rust-clippy
- [x] Trim each deps archive to the cargo commands its consumers need
- [x] Compress deps archives with zstd -19 --long=27
- [x] Measure after and compare
- [ ] Measure in CI

## Local measurements

Rebuild of the Rust checks with deps cached, 3 cores per build (this Mac is ~3x the CI runner):

| | before | after |
|---|---|---|
| nextest compile | 39s (release) | 14s (dev) |
| rust-test | 57s | 31s |
| rust-clippy | 9s | 10s |
| build | 18s | 18s |
| all three in parallel | 69-89s | 41s |

Deps archives a Rust-changing PR downloads: 583 MiB before; 358 MiB (dev) + 238 MiB (release) = 596 MiB after.

-19 --long=27 got them to 262 + 182 MiB, but compressing took ~5 minutes per archive on the CI runner (cold run on #88), against ~2s for --long=27 at the default level.
