---
# obelus-dea0
title: Drop the gpui-kit fork patch once every upstream change is released
status: scrapped
type: task
priority: normal
created_at: 2026-12-11T16:58:01Z
updated_at: 2026-12-16T22:35:49Z
parent: obelus-yzuw
blocked_by:
    - obelus-x9va
    - obelus-a2jm
    - obelus-n4nb
    - obelus-585p
    - obelus-r3y2
    - obelus-iler
    - obelus-wnuy
---

Last step of obelus-yzuw. Follows docs/gpui-kit-fork.md ("Bumping gpui-kit" and "Retiring the fork").

Each upstream task under obelus-yzuw is done once its change is on the integration branch and its PR is open. This task tracks the rest: getting each PR merged and released. On each gpui-kit bump while the patch is in place, drop the topics the new release contains (cut `obelus/vA.B.C` from the tag and cherry-pick only what's left). Once none are left, remove `[patch.crates-io]` and go back to crates.io.

| Upstream task | PR | Released in |
| --- | --- | --- |
| obelus-x9va: clamp the pinned header's horizontal pin | — | — |
| obelus-a2jm: keep a header-row top in rebuild_at_anchor | — | — |
| obelus-n4nb: DiffFile accessor giving a context row both positions | — | — |
| obelus-585p: full-width split-view line annotations | — | — |
| obelus-r3y2: a click anywhere on a file header toggles its collapse | — | — |
| obelus-iler: one line-number column in the unified diff | — | — |
| obelus-wnuy: a fill and left edge for selected diff lines | — | — |

Fill in the PR and release columns as they happen. If an upstream PR is declined, decide with the user whether obelus keeps carrying it on the integration branch or drops the feature.

## Todo
- [ ] Every PR above is merged upstream
- [ ] obelus is bumped to a release that contains them all
- [ ] `[patch.crates-io]` is removed; local validation and `nix flake check` pass

## Reasons for Scrapping

obelus is taking its own copy of gpui-kit's Diff component (docs/specs/2026-12-16-own-the-diff.md), so this is no longer an upstream change. The fork patch stays for future changes outside the diff (the user's decision), and no upstream change is left to track.
