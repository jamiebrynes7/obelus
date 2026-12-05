---
# obelus-waxq
title: Compare syntect and gpui-kit's tree-sitter highlighting on real diffs
status: todo
type: task
priority: low
created_at: 2026-12-05T23:05:17Z
updated_at: 2026-12-05T23:05:17Z
---

Spawned by obelus-g5tn. With the Obelus syntax palette in place, what remains between syntect and tree-sitter is scoping: syntect's Rust grammar leaves #[derive(...)] names and most type references (Duration, HashMap) unscoped, so they render as plain text.

Switch gpui-kit's syntect feature for tree-sitter plus a handful of tree-sitter-<lang> features on a scratch branch, render diff-syntax-roles and open-review-session in both appearances, and decide whether to switch. Weigh the grammar set: gpui-kit's tree-sitter covers 36 languages (no Nix, Dockerfile, HCL), syntect about 200, arborium about 100 (via DiffState::with_syntax_highlighter).

- [ ] Before/after renders of both scenarios under tree-sitter
- [ ] Decision recorded here, with the grammar coverage trade-off
