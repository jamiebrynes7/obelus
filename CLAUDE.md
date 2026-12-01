# obelus

Freshness: 2026-12-01

A native macOS review queue for coding agents (Rust, gpui). Design:
`docs/specs/2026-11-28-obelus.md`. Work is tracked with beans in `.beans/`.

## Commands

The toolchain comes from the flake's devShell (`.envrc` loads it). In a non-interactive shell,
prefix commands with `direnv exec .`, or `cargo` is not on `PATH`. This is the local validation
that mirrors CI; run it before committing:

```bash
direnv exec . bash -c "cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ast-grep scan --no-ignore hidden"
```

`nix flake check` is what CI runs (`.github/workflows/ci.yml`): `build`, `rust-test`
(nextest), `rust-fmt`, `rust-clippy` (`-D warnings`), `nixfmt` and `ast-grep`. The flake targets
`aarch64-darwin` only.

A fresh worktree needs `direnv allow .` once before any of the above.

To render obelus-app to PNG headlessly (UI scenarios), use the `producing-ui-evidence` skill.

## Layout

A Cargo workspace (built with crane): every `crates/<name>/` with a `Cargo.toml` is a member.
Shared dependencies go in the root `[workspace.dependencies]`; `Cargo.lock` is committed.

`flake.nix` stays minimal and wires up what lives in `nix/`: `package.nix` assembles Obelus.app
around the crane build, `home-manager.nix` is `homeModules.default`, and `checks/` holds the
`bundle-layout` and `home-manager-module` checks (Python, for `plistlib`).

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

### Commit messages

Subject format is `<area>: <imperative summary>` — no Conventional Commits type prefixes (`feat:`, `fix:`, `chore:`).

- Scope to the specific area the change lives in — name the crate or subsystem, not a generic `src:`. Draw on the spec's components (`obelusd:`, `cli:`, `app:`, `protocol:`, `store:`). Other areas: `ci:`, `flake.nix:`, `docs:`, `.claude/skills:`.
- `beans:` is for issue-tracker housekeeping (creating, closing, archiving beans) — not for application code.
- When a bean tracks the work, reference its id in the commit body as a trailer: a `Bean: <id>` line at the end, e.g.

  ```
  obelusd: accept connections on the Unix socket

  Bean: obelus-xxxx
  ```
