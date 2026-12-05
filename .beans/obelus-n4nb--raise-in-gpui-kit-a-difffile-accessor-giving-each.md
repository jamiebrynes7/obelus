---
# obelus-n4nb
title: 'Raise in gpui-kit: a DiffFile accessor giving each patch row both positions'
status: todo
type: task
created_at: 2026-12-05T15:49:28Z
updated_at: 2026-12-05T15:49:28Z
parent: obelus-yzuw
---

Upstream half of obelus-mnfj; see that bean for why obelus needs it.

`DiffFile::source_lines()` reports a context line once, at its modified position, the same way as an added line. Offer a small `DiffFile` accessor that gives each patch row both positions (same shape as gpui-kit #4139).

- [ ] Agree with the user how to raise it (issue or PR)
- [ ] Raised with longbridge/gpui-kit
- [ ] Released in a gpui-kit version
