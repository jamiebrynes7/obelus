# obelus

Freshness: 2026-11-28

A native macOS review queue for coding agents (Rust, gpui). Design:
`docs/specs/2026-11-28-obelus.md`. Work is tracked with beans in `.beans/`.

## Commands

The toolchain comes from the flake's devShell (`.envrc` loads it). In a non-interactive shell,
prefix commands with `direnv exec .`, or `cargo` is not on `PATH`:

```bash
direnv exec . bash -c "cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace"
```

`nix flake check` is what CI runs (`.github/workflows/ci.yml`): `build`, `rust-test`
(nextest), `rust-fmt`, `rust-clippy` (`-D warnings`) and `nixfmt`. The flake targets
`aarch64-darwin` only.

A fresh worktree needs `direnv allow .` once before any of the above.

## Layout

A Cargo workspace (built with crane): every `crates/<name>/` with a `Cargo.toml` is a member.
Shared dependencies go in the root `[workspace.dependencies]`; `Cargo.lock` is committed.

## Conventions

### Commit messages

Subject format is `<area>: <imperative summary>` — no Conventional Commits type prefixes (`feat:`, `fix:`, `chore:`).

- Scope to the specific area the change lives in — name the crate or subsystem, not a generic `src:`. Draw on the spec's components (`obelusd:`, `cli:`, `app:`, `protocol:`, `store:`). Other areas: `ci:`, `flake.nix:`, `docs:`, `.claude/skills:`.
- `beans:` is for issue-tracker housekeeping (creating, closing, archiving beans) — not for application code.
- When a bean tracks the work, reference its id in the commit body as a trailer: a `Bean: <id>` line at the end, e.g.

  ```
  obelusd: accept connections on the Unix socket

  Bean: obelus-xxxx
  ```
