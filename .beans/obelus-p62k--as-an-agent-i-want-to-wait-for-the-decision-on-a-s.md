---
# obelus-p62k
title: As an agent, I want to wait for the decision on a session I filed
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-29T18:32:36Z
parent: obelus-255b
blocked_by:
    - obelus-c3u2
    - obelus-asbj
    - obelus-60vm
    - obelus-dzty
    - obelus-lfky
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Protocol (`wait`, `decide`), CLI: `obelus`, Data flow

## What to build

`obelus wait <id>` blocks until the session is decided and prints the decision JSON. It is safe to re-run. `decide` records a decision exactly once.

## Acceptance criteria

- [ ] A blocked `obelus wait` is released by a `decide` and prints the decision JSON (spec shape, plus `id`)
- [ ] `obelus wait` on an already-decided session returns immediately with the same JSON
- [ ] `--timeout` elapsing first prints `{"id":…,"status":"pending"}` and exits 3
- [ ] An unknown id exits 2; a second `decide` on a session is rejected and the first decision stands
- [ ] Verified by committed tests that `nix flake check` runs: daemon integration tests where a test client plays the decider
