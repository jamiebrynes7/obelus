---
# obelus-4v3e
title: Fix comment_on_diff test calling Client::connect with a socket path
status: completed
type: bug
priority: critical
created_at: 2026-12-02T11:00:43Z
updated_at: 2026-12-02T11:03:15Z
parent: obelus-255b
---

main fails CI (run 46861907615, commit 9c14dcc): clippy cannot compile obelus-app's comment_on_diff test.

PR #44 (obelus-7juh) changed `Client::connect` to take no arguments; tests that need a specific socket now call `Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))`. PR #43 (obelus-9eub) landed `crates/obelus-app/tests/comment_on_diff.rs` written against the old signature, calling `Client::connect(&daemon.home().socket())` at lines 66, 194 and 416. Each PR was green alone; they merged ~30s apart.

- [x] Switch the three calls in comment_on_diff.rs to the connect_with_options form the other app tests use
- [x] Full local validation passes on the branch

## Summary of Changes

Switched the three `Client::connect(&daemon.home().socket())` calls in `crates/obelus-app/tests/comment_on_diff.rs` to `Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))`, matching the other app tests. Full local validation passes.
