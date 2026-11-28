# obelus

Freshness: 2026-11-28

A native macOS review queue for coding agents (Rust, gpui). Design:
`docs/specs/2026-11-28-obelus.md`. Work is tracked with beans in `.beans/`.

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
