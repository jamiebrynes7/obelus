# obelus

Freshness: 2026-12-20

A native macOS review queue for coding agents (Rust, gpui). Design:
`docs/specs/2026-11-28-obelus.md`. Work is tracked with beans in `.beans/`.

Domain words are defined in `docs/vocabulary.md`, which is current. Specs record decisions at a
point in time and keep the words of their day. A change that adds or renames a concept updates
the vocabulary in the same commit.

## Commands

The toolchain comes from the flake's devShell (`.envrc` loads it). In a non-interactive shell,
prefix commands with `direnv exec .`, or `cargo` is not on `PATH`. This is the local validation
that mirrors CI; run it before committing:

```bash
direnv exec . bash -c "cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ast-grep scan --no-ignore hidden"
```

`nix flake check` is what CI runs (`.github/workflows/ci.yml`): `build`, `rust-test`
(nextest), `rust-fmt`, `rust-clippy` (`-D warnings`), `nixfmt`, `ast-grep` and `deny-plannotator`. The flake targets
`aarch64-darwin` only.

A fresh worktree needs `direnv allow .` once before any of the above.

To render obelus-app to PNG headlessly (UI scenarios), use the `producing-ui-evidence` skill.

## Layout

A Cargo workspace (built with crane): every `crates/<name>/` with a `Cargo.toml` is a member.
Shared dependencies go in the root `[workspace.dependencies]`; `Cargo.lock` is committed.
`crates/obelus-diff` is our own copy of gpui-kit's Diff component. Change diffs there; importing
gpui-kit's Diff is an ast-grep error (`no-gpui-kit-diff`).
The gpui-kit crates come from a fork through the root `[patch.crates-io]`; bump or change them
only as `docs/gpui-kit-fork.md` describes.

`flake.nix` stays minimal and wires up what lives in `nix/`: `package.nix` assembles Obelus.app
around the crane build, `home-manager.nix` is `homeModules.default`, and `checks/` holds the
`bundle-layout` and `home-manager-module` checks (Python, for `plistlib`) and the
`deny-plannotator` check (Python, against the project hook).

## Conventions

### No comments

No file in this repo carries comments: not Rust (doc comments `///` and `//!` included), not
Nix, not YAML. Put the reasoning in names, types, tests and the commit message; when code seems
to need a comment, rename or extract until it does not. To suppress a Rust lint, use
`#[expect(lint, reason = "...")]`.

The `ast-grep` flake check enforces this with one rule per language in `ast-grep/rules/`,
covering every tracked `.rs`, `.nix`, `.yml` and `.yaml` file except `.beans.yml`, which the
beans CLI generates. Run the rule tests with
`direnv exec . ast-grep test --skip-snapshot-tests`. `--no-ignore hidden` on the scan is what
brings `.github/` in.

### Code style

`docs/code-style.md` covers how Rust here is organized and written: constructors and methods
over free functions, module grouping, no re-exports, names that don't stand in for comments, and
domain logic kept apart from gpui. Follow it in new code. ast-grep and clippy (workspace
`[lints]`) enforce part of it. Some ast-grep rules carry a ratchet `ignores:` list of files that
broke the rule when it landed. Delete a file's entry when you fix it, and never add one.

### User reviews go through obelus

Every user review in this repo goes through the `requesting-user-review` skill, whatever a
skill says. Any skill that calls plannotator (the global `brainstorming`, `writing-plans` and
`plannotator:user-code-review`, or a project skill) maps onto obelus here:

- `plannotator annotate [flags] <file>` → file `<file>` as a document.
- `plannotator review` → file a code review.
- `requesting-user-review` owns acting on the decision. It handles `changes_requested`
  (plannotator's `annotated`) itself, re-filing until the decision is `approved` or
  `dismissed`; the calling skill's `annotated` routing does not apply. The calling skill then
  routes that final `approved` or `dismissed` its own way.

`.claude/settings.json` backs this with a `PreToolUse` hook on Bash,
`.claude/hooks/deny-plannotator.jq`, that denies a command running `plannotator` directly
(text that only mentions it, in quotes or a heredoc body, passes). When it fires, re-route
through `requesting-user-review` in the same turn. The `deny-plannotator` flake check pipes
payloads through the hook as `settings.json` wires it.

### Commit messages

Subject format is `<area>: <imperative summary>` — no Conventional Commits type prefixes (`feat:`, `fix:`, `chore:`).

- Scope to the specific area the change lives in — name the crate or subsystem, not a generic `src:`. Draw on the spec's components (`obelusd:`, `cli:`, `app:`, `protocol:`, `store:`). Other areas: `ci:`, `flake.nix:`, `docs:`, `.claude/skills:`.
- `beans:` is for issue-tracker housekeeping (creating, closing, archiving beans) — not for application code.
- When a bean tracks the work, reference its id in the commit body as a trailer: a `Bean: <id>` line at the end, e.g.

  ```
  obelusd: accept connections on the Unix socket

  Bean: obelus-xxxx
  ```
