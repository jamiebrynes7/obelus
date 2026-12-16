# Patching gpui-kit through a fork

Obelus depends on gpui-kit (longbridge/gpui-kit) from crates.io. Some obelus bugs and features can
only be fixed inside gpui-kit. We fix those upstream, but we don't wait for a release to use the fix: obelus builds against a fork of
gpui-kit that carries our unreleased changes on top of the release we're on.

Upstream stays the home of the code. The fork only carries changes that are on their way upstream.

The Diff component is the exception: obelus has its own copy, `crates/obelus-diff`, and diff changes
are made there and stay there.

The fork carries no changes as of 2026-12-16. It stays in place for the next one.

## Why the Diff component is vendored and the rest is not

A fork keeps upstream as the source of truth, which suits a small fix: it goes upstream, reaches a
release within about a week, and drops out of the fork. A vendored copy drifts, and upstream's fixes
have to be ported by hand.

For the Diff component the drift is the point. Every change we had queued for upstream was a diff
change, and redrawing its code rows for faster scrolling is too large to offer upstream or to carry
across version bumps. `docs/specs/2026-12-16-own-the-diff.md` records the decision.

## Upstream's cadence

gpui-kit releases about once a week, tagged `vX.Y.Z` on `main`. `main` moves fast as a whole (around
250 commits a week), but most components move slowly. So a change written against `main` usually
cherry-picks cleanly onto the latest release, and a merged change reaches a release within about a
week.

## Branches

The fork is `jamiebrynes7/gpui-kit`, a GitHub fork of `longbridge/gpui-kit`.

| Branch | Based on | Holds | Used by |
| --- | --- | --- | --- |
| `<area>/<topic>` | upstream `main` | one change, with its upstream test | the upstream PR |
| `obelus/vX.Y.Z` | the release tag `vX.Y.Z` | the tag plus a cherry-pick of every topic not yet in that release | obelus's `[patch.crates-io]` |

- A topic branch is what upstream reviews, so it follows upstream's conventions (its commit style,
  its tests, its doc comments), not obelus's.
- Only obelus builds against `obelus/vX.Y.Z`. Backport conflicts are resolved in the cherry-pick on
  that branch; topic branches stay clean against `main`.
- Never rebase or force-push an integration branch that obelus's `Cargo.lock` pins. Add commits on
  top, or cut a new integration branch for a new release.

## How obelus uses the fork

The gpui-kit crates depend on each other by path inside their workspace. Patching only
`gpui-component` from git would pull a second copy of `gpui-base` alongside the crates.io one and
break the types between them. So `[patch.crates-io]` in the root `Cargo.toml` covers the whole
family obelus resolves:

```toml
[patch.crates-io]
gpui-kit = { git = "https://github.com/jamiebrynes7/gpui-kit", branch = "obelus/v0.13.0" }
gpui-base = { git = "https://github.com/jamiebrynes7/gpui-kit", branch = "obelus/v0.13.0" }
gpui-component = { git = "https://github.com/jamiebrynes7/gpui-kit", branch = "obelus/v0.13.0" }
gpui-component-macros = { git = "https://github.com/jamiebrynes7/gpui-kit", branch = "obelus/v0.13.0" }
gpui-kit-assets = { git = "https://github.com/jamiebrynes7/gpui-kit", branch = "obelus/v0.13.0" }
```

The `[workspace.dependencies]` entry stays at the release version (`0.13.0`), so the patch only
swaps the source. `Cargo.lock` pins the integration branch's commit; crane fetches that commit, so
builds are reproducible without a branch lookup.

## Landing a change

1. Make the change on a `<area>/<topic>` branch from upstream `main`, with a test in upstream's
   suite.
2. Cherry-pick it onto `obelus/vX.Y.Z`, push, and move obelus's `Cargo.lock` to the new commit
   (`cargo update -p gpui-component`). The obelus change that uses it lands in the same obelus PR or
   right after it.
3. Open the upstream PR from the topic branch to `longbridge/gpui-kit` `main`. This is outward-facing:
   agree each PR with the user before opening it.
4. Follow review on the topic branch. If review changes the patch, cherry-pick the follow-up onto the
   integration branch too, so obelus runs what upstream merges.

The obelus bean for an upstream change is done once the change is on the integration branch and its
PR is open; the obelus bean that consumes it is unblocked from that point. Whether the PR has been
released is tracked in one place, the task that removes the patch (see below).

## Bumping gpui-kit

On a bump to release `vA.B.C`:

1. List the topics on the current integration branch and check each one's upstream PR.
2. Cut `obelus/vA.B.C` from the tag `vA.B.C`. Cherry-pick only the topics that release doesn't
   contain; topics merged before the tag drop out on their own.
3. Point every `[patch.crates-io]` entry at the new branch, bump `[workspace.dependencies]`, and
   update `Cargo.lock`. Do this even when nothing is left to cherry-pick: a bump never drops the
   patch, so the fork is ready for the next change.
4. Keep old integration branches until no obelus commit on `main` needs them; deleting the branch an
   older obelus commit pins breaks building that commit.

## Retiring the fork

Nothing removes `[patch.crates-io]` today: we chose to keep the fork in place for the next change.
While it carries nothing, dropping the section and building from crates.io gives the same code.
