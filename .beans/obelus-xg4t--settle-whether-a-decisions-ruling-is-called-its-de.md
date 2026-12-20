---
# obelus-xg4t
title: Settle whether a decision's ruling is called its decision or its verdict
status: todo
type: task
priority: low
created_at: 2026-12-09T15:42:41Z
updated_at: 2026-12-20T10:20:32Z
parent: obelus-255b
---

Spawned by obelus-z2x1's ontological review (pre-existing).

"Decision" names both the whole record (verdict, comment, annotations, decided_at) and its `decision` field on the wire and in the spec (docs/specs/2026-11-28-obelus.md, Session model), while the protocol crate calls that field `Ruling.verdict` (`Verdict` enum). Agents and docs end up saying "the decision's decision".

- [ ] Pick one name for the approved / changes_requested / dismissed value and align the spec, the protocol type and the CLI docs (a wire rename needs a protocol decision)


## Settled (2026-12-20)

The user chose **verdict**: the wire field `decision` becomes `verdict`. "Decision" collapses into **Ruling**: Verdict is the outcome; Ruling = verdict + comment + annotations, both sent and stored; the case carries `decided_at`; the states are pending / decided. This ships in one protocol bump with the session → case rename: obelus-4r5u under epic obelus-04d3. Close this when that lands.
