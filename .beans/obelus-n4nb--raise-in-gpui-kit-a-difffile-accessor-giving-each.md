---
# obelus-n4nb
title: 'Raise in gpui-kit: a DiffFile accessor giving each patch row both positions'
status: scrapped
type: task
priority: normal
created_at: 2026-12-05T15:49:28Z
updated_at: 2026-12-16T22:35:48Z
parent: obelus-yzuw
blocked_by:
    - obelus-kh84
---

Upstream half of obelus-mnfj; see that bean for why obelus needs it.

`DiffFile::source_lines()` reports a context line once, at its modified position, the same way as an added line. Offer a small `DiffFile` accessor that gives each patch row both positions (same shape as gpui-kit #4139).

Landed through the gpui-kit fork (docs/gpui-kit-fork.md). Done once the change is on the integration branch and its upstream PR is open; obelus-dea0 tracks the release.

- [ ] Topic branch `diff/<topic>` from upstream `main`, with a test in upstream's suite
- [ ] Cherry-picked onto the integration branch; obelus's `Cargo.lock` moved to it
- [ ] Upstream PR opened (agreed with the user first)

## Reasons for Scrapping

obelus is taking its own copy of gpui-kit's Diff component (docs/specs/2026-12-16-own-the-diff.md), so this is no longer an upstream change. obelus-mnfj makes it in `obelus-diff` and holds these notes.
