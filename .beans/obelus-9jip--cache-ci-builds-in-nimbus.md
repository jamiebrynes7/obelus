---
# obelus-9jip
title: Cache CI builds in nimbus
status: in-progress
type: task
priority: normal
created_at: 2026-11-28T20:15:40Z
updated_at: 2026-11-28T20:16:08Z
---

Read from and push to nimbus in CI, following nimbus docs/usage/github-actions.md, with the read token loaded from 1Password.

- [x] Load nimbus read token from 1Password into a netrc
- [x] Install upstream Nix with nimbus as a substituter
- [x] Push main's builds with niks3-action (OIDC)
- [ ] Provision: read token, 1Password item, OP service account secret, trust rule
