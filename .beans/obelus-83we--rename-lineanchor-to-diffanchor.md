---
# obelus-83we
title: Rename LineAnchor to DiffAnchor
status: todo
type: task
priority: low
created_at: 2026-12-05T10:33:10Z
updated_at: 2026-12-05T10:33:10Z
parent: obelus-255b
---

Spawned by obelus-07ln (ontological review, Entrenched). The diff's draft anchor type is LineAnchor while its DraftAnchor variant is Diff and the protocol's is Anchor::Diff; BlockAnchor, beside it, also carries lines. Rename LineAnchor to DiffAnchor so the type, its DraftAnchor variant and the protocol agree.

- [ ] Rename LineAnchor to DiffAnchor in crates/obelus-app
