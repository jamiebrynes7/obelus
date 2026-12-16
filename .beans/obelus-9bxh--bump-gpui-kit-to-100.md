---
# obelus-9bxh
title: Bump gpui-kit to 1.0.0
status: todo
type: task
priority: normal
created_at: 2026-12-16T15:10:26Z
updated_at: 2026-12-16T22:35:49Z
blocking:
    - obelus-x9va
    - obelus-a2jm
    - obelus-n4nb
    - obelus-585p
    - obelus-r3y2
    - obelus-iler
---

Follow-up to obelus-kh84, which put obelus on the fork's integration branch `obelus/v0.13.0`. Upstream has since tagged `v1.0.0`.

Bump the way docs/gpui-kit-fork.md ("Bumping gpui-kit") describes: cut `obelus/v1.0.0` from the tag `v1.0.0` on `jamiebrynes7/gpui-kit`, cherry-pick any topics on `obelus/v0.13.0` that 1.0.0 does not contain, point every `[patch.crates-io]` entry at the new branch, bump `[workspace.dependencies]` to `1.0.0`, and update `Cargo.lock`. Fix whatever API breaks the major version brings. Keep `obelus/v0.13.0` while an obelus commit on `main` still pins it.

The bump keeps the patch in place even if no topic is left to carry, as the doc's bump steps say: removing `[patch.crates-io]` belongs to obelus-dea0, which is also where each topic's release is recorded. For each topic with an upstream PR, record in dea0's table whether 1.0.0 contains it.

## Todo
- [ ] Topics on `obelus/v0.13.0` checked against 1.0.0; any with an upstream PR recorded in obelus-dea0's table
- [ ] `obelus/v1.0.0` cut from `v1.0.0`, even with no topics to carry, and any outstanding topics cherry-picked
- [ ] `[patch.crates-io]` and `[workspace.dependencies]` point at 1.0.0; `Cargo.lock` pins the commit
- [ ] Code compiles and behaves against 1.0.0 (UI scenarios render as before)
- [ ] Local validation and `nix flake check` pass

## obelus-diff

The fork's diff topics are scrapped and obelus-dea0 with them, so there are no topics to carry and no table to fill in; the patch stays. Once obelus-yuiw lands, this bump also adapts `obelus-diff` to the 1.0.0 API. Our copy does not pick up 1.0.0's diff changes automatically; list them and decide which to port.
