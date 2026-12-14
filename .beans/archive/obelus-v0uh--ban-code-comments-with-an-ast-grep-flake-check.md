---
# obelus-v0uh
title: Ban code comments with an ast-grep flake check
status: completed
type: task
priority: normal
created_at: 2026-11-28T20:29:19Z
updated_at: 2026-11-28T20:34:26Z
---

LLM-written comments are low value, so obelus bans them outright, in Rust, Nix and YAML, and enforces it in CI. The comment-cleanup agent goes, since there is nothing left for it to sweep.

Decisions: the ban covers every comment, doc comments (`///`, `//!`) included, since obelus ships binaries and nothing needs rustdoc. There is no `// SAFETY:` exception yet; add one if `unsafe` appears. Suppressing a lint takes `#[expect(..., reason = "...")]` so the reasoning lives in an attribute, not a comment.

## Acceptance criteria

- `nix flake check` has a check that fails on any comment in a tracked Rust, Nix or YAML file (`.beans.yml` excepted, as beans generates it), naming file and line.
- Comment markers inside string literals (a URL, a shell snippet in a Nix or YAML string) do not trip it.
- `ast-grep` is in the devShell, so the same scan runs locally.
- CLAUDE.md states the rule and how to run the scan.
- The bean-workflow skills and agents stop telling agents to write comments, and drop the comment-cleanup pass.

## Todo

- [x] ast-grep project config and no-comments rule
- [x] Flake check and devShell package
- [x] Prove it fails on a comment and passes on a string containing //
- [x] Extend to Nix and YAML; strip existing comments; remove comment-cleanup
- [x] CLAUDE.md
- [x] Update skill/agent comment guidance

## Summary of Changes

Comments are banned in every tracked Rust, Nix and YAML file. `ast-grep/rules/` holds one rule per language, each with rule tests that also pin that comment markers inside strings are not flagged. The `ast-grep` flake check runs those tests and scans every .rs/.nix/.yml/.yaml file in the flake source; `--no-ignore hidden` brings `.github/` in, and `.beans.yml` is exempt because beans generates it. Existing comments in flake.nix and ci.yml are gone. CLAUDE.md is the single statement of the policy and its local validation command now includes the scan; the implementer skills point at it. The comment-cleanup agent is removed and Step 5 review is two read-only passes.
