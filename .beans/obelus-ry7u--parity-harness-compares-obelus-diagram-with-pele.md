---
# obelus-ry7u
title: Parity harness compares obelus-diagram with Pele
status: todo
type: task
created_at: 2026-12-02T19:50:09Z
updated_at: 2026-12-02T19:50:09Z
parent: obelus-qf2w
---

**Spec:** `docs/specs/2026-12-02-mermaid-flowcharts.md` — Port, don't embed; Pinned upstream; A crate of its own; Parity testing against Pele itself

## What to build

The `obelus-diagram` workspace crate, with its interface but no drawing yet: Mermaid source in, Pele-identical SVG or a "can't draw" error (unsupported diagram type, or parse error) out. Every input currently gets "can't draw".

A parity test runs the pinned Pele release (1.13.0) under Node over Pele's flowchart corpus and compares each case with the crate's output byte for byte. Every corpus case starts on an "expected to differ" list.

## Acceptance criteria

- [ ] The parity test runs in `cargo test` inside the devShell and in `nix flake check`, against the same pinned Pele release in both.
- [ ] With Node or the pinned Pele unavailable, the parity test fails with a message naming what's missing; it does not skip.
- [ ] A corpus case that differs and is not on the "expected to differ" list fails the test, naming the case.
- [ ] A case on the "expected to differ" list that now matches fails the test, naming the case, so the list can only shrink.
- [ ] Reference SVGs are produced at test time; none are committed.
- [ ] Pele's MIT licence notice ships with the crate.

## Constraints

- `obelus-diagram` has no gpui dependency.
- Node is a dev/test-time tool only: the Obelus.app package does not depend on it.
