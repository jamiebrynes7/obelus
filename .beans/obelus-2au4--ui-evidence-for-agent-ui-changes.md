---
# obelus-2au4
title: UI evidence for agent UI changes
status: todo
type: epic
created_at: 2026-11-30T23:55:46Z
updated_at: 2026-11-30T23:55:46Z
---

**Goal:** Let agents render the real obelus-app UI headlessly into before/after PNGs and put them in front of the user in an optional acceptance pass before the review loop.

**Spec:** docs/specs/2026-11-30-ui-evidence.md

**Testing seam:** Compilation of the `ui-scenarios` example via the existing `clippy --all-targets` / `cargo test` checks; running scenarios and one plannotator acceptance page by hand. No automated rendering test (Metal in the nix sandbox is unverified).
