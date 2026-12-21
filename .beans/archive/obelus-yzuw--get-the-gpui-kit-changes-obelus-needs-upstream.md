---
# obelus-yzuw
title: Get the gpui-kit changes obelus needs upstream
status: scrapped
type: epic
priority: normal
created_at: 2026-12-05T15:49:15Z
updated_at: 2026-12-16T22:35:49Z
---

Obelus bugs and features that can only be fixed in gpui-kit (longbridge/gpui-kit, crates/component), because obelus can't reach the state involved or the component owns the layout.

Each change goes upstream as a PR, and obelus uses it straight away from a fork that carries unreleased changes on top of the release obelus is on. The full strategy (branches, the `[patch.crates-io]` setup, bumping, retiring the fork) is in docs/gpui-kit-fork.md.

## Order
1. Land these beans and the strategy doc.
2. obelus-eiq8: bump gpui-kit to 0.13.0, so cherry-picks from `main` are nearly clean.
3. obelus-kh84: fork to `jamiebrynes7/gpui-kit`, cut `obelus/v0.13.0`, point obelus at it. Then the upstream tasks one at a time: topic branch from `main`, cherry-pick onto the integration branch, move obelus's `Cargo.lock`.
4. Open each upstream PR (agreed with the user first) and get it merged.
5. obelus-dea0: carry the fork across bumps until every change is released, then remove the patch.

An upstream task is done once its change is on the integration branch and its PR is open; the obelus bean it blocks can start then. obelus-dea0 tracks PRs and releases.

| Upstream task | Unblocks |
| --- | --- |
| obelus-x9va: clamp the pinned header's horizontal pin | obelus-m69u |
| obelus-a2jm: keep a header-row top in rebuild_at_anchor | obelus-s9wv |
| obelus-n4nb: DiffFile accessor giving a context row both positions | obelus-mnfj |
| obelus-585p: full-width split-view line annotations | obelus-fiti |
| obelus-r3y2: a click anywhere on a file header toggles its collapse | drops obelus-app's copied file header |
| obelus-iler: one line-number column in the unified diff | obelus-zo6e |
| obelus-wnuy: a fill and left edge for selected diff lines | obelus-29ft |

Beans that might also need gpui-kit but have not been checked yet: obelus-vtsa (Button aria label), obelus-e4w9 (is a line visible).

## Reasons for Scrapping

obelus is taking its own copy of gpui-kit's Diff component (docs/specs/2026-12-16-own-the-diff.md), so this is no longer an upstream change. All seven upstream tasks were Diff changes and are now obelus work. The fork stays set up for future changes outside the diff.
