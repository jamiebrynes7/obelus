---
# obelus-s0e1
title: Encode the code-organization audit as lint rules and a code-style guide
status: completed
type: task
priority: normal
created_at: 2026-12-20T10:14:48Z
updated_at: 2026-12-20T10:24:46Z
parent: obelus-04d3
---

The 2026-12-20 code organization audit (reviewed as ob-7k0sxj) decomposed into enforceable rules.

- [x] ast-grep rules: no-reexport, one-word underscore names, no sibling *_tests modules — each with rule tests and a ratchet ignores list of today's offenders
- [x] workspace clippy lints: allow_attributes(+_without_reason), self_named_module_files; fix their current hits (let_underscore_must_use dropped: its hits discard #[must_use] bools, where let _ = is the idiom)
- [x] docs/code-style.md for the rules ast-grep/clippy cannot check
- [x] docs/vocabulary.md with the settled domain language
- [x] CLAUDE.md points at both

## Summary of Changes

- ast-grep rules no-reexport, underscore-name-one-word and no-sibling-test-module, with rule tests and ratchet ignores lists of today's offenders.
- Workspace clippy lints allow_attributes, allow_attributes_without_reason and self_named_module_files; fixed their four hits (two #[allow] → #[expect], two modules → mod.rs form).
- docs/code-style.md and docs/vocabulary.md; CLAUDE.md points at both.
- Filed epic obelus-04d3 with the cleanup tasks. Reviewed as ob-1cij17 (approved).
