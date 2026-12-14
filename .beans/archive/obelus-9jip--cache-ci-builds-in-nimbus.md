---
# obelus-9jip
title: Cache CI builds in nimbus
status: completed
type: task
priority: normal
created_at: 2026-11-28T20:15:40Z
updated_at: 2026-11-28T20:24:46Z
---

Read from and push to nimbus in CI, following nimbus docs/usage/github-actions.md, with the read token loaded from 1Password.

- [x] Load nimbus read token from 1Password into a netrc
- [x] Install upstream Nix with nimbus as a substituter
- [x] Push main's builds with niks3-action (OIDC)
- [x] 1Password vault dev-obelus, item nimbus-gha-obelus, service account gha-obelus (read_items), repo secret OP_SERVICE_ACCOUNT_TOKEN
- [x] Mint nimbus read token gha-obelus and paste it into nimbus-gha-obelus/credential
- [x] Trust rule admitting obelus main pushes

## Summary of Changes

CI reads from nimbus with a `read` token (label `gha-obelus`) loaded from 1Password (`dev-obelus`/`nimbus-gha-obelus`, via service account `gha-obelus` and repo secret `OP_SERVICE_ACCOUNT_TOKEN`). It pushes with niks3-action over OIDC, admitted by the `obelus-main` trust rule, on main only. Nix is upstream (`determinate: false`). Run 46185801734 pushed the package and check outputs, and the read token can fetch them back from nimbus.

The repo now lands changes through PRs: rebase-only merges, auto-merge, branches deleted after merge, and a `main` ruleset requiring `flake-check`.
