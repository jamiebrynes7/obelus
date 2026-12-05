---
# obelus-yzuw
title: Get the gpui-kit changes obelus needs upstream
status: todo
type: epic
priority: normal
created_at: 2026-12-05T15:49:15Z
updated_at: 2026-12-05T15:49:37Z
---

Obelus bugs and features that can only be fixed in gpui-kit (longbridge/gpui-kit, crates/component), because obelus cannot reach the state involved or the component owns the layout.

Each upstream change is a task under this epic: raise it with longbridge/gpui-kit (an issue or a PR; opening either is outward-facing, so agree it with the user first) and complete the task once a gpui-kit release carries it. The obelus bean that consumes the release is blocked by that task, so it is not picked up while the release is still pending.

| Upstream task | Unblocks |
| --- | --- |
| obelus-x9va: clamp the pinned header's horizontal pin | obelus-m69u |
| obelus-a2jm: keep a header-row top in rebuild_at_anchor | obelus-s9wv |
| obelus-n4nb: DiffFile accessor giving a context row both positions | obelus-mnfj |
| obelus-585p: full-width split-view line annotations | obelus-fiti |

Beans that might also need gpui-kit but have not been checked yet: obelus-zo6e (one line-number column), obelus-vtsa (Button aria label), obelus-r8yr (header click target), obelus-lzmh (header line-count colours), obelus-e4w9 (is a line visible).
