---
# obelus-4r5u
title: 'Bump the protocol: session to case, decision field to verdict, Decision into Ruling, document subject'
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-20T10:20:12Z
parent: obelus-04d3
blocked_by:
    - obelus-s0e1
    - obelus-cfei
    - obelus-30ne
---

One protocol version bump that brings the wire, the store, the CLI and the skills in line with `docs/vocabulary.md` (obelus-s0e1). It settles obelus-xg4t and lands four renames together:

1. **session → case** everywhere:
   - `SessionId` → `CaseId` (ids stay `ob-…`), `Session` → `Case`, `NewSession`, `SessionSummary`, `IndexedSession` and the rest
   - the `obelus://session/<id>` URL scheme → `obelus://case/<id>` (`SessionUrl` → `CaseUrl`)
   - the store's on-disk directory names, with a one-time migration of existing stores on daemon start
   - CLI JSON fields and output, agent skills, and the spec (as a dated note)
2. **The wire field `decision`** (`"decision": "approved" | "changes_requested" | "dismissed"`) → **`verdict`**.
3. **Decision collapses into Ruling:**
   - Verdict is the outcome. Ruling = verdict + comment + annotations, and is what is sent and stored.
   - The case carries `decided_at`.
   - The noun "Decision" goes from code, wire, store records (`decision_record.rs`, `decision.json`), UI copy and skills.
   - A case is **pending** or **decided**; the sidebar's "Done" section header becomes "Decided".
4. **`Subject::Annotate` → `Subject::Document`.** On the wire this is the `kind` value. The CLI verb stays `obelus annotate`.

## Scope

- **Crates:** obelus-protocol (types, wire, version constant), obelusd (store layout + migration, records, handler), obelus-client, the CLI (output JSON, `wait`/`decide` wording), and obelus-app (identifiers, sidebar header, copy).
- **Outside the crates:** skills under `.claude/skills/` (`requesting-user-review` and its JSON handling of `decision`), the home-manager module if it names anything, and `CLAUDE.md`'s "User reviews go through obelus" section, which speaks of `changes_requested` / decisions.
- **Before starting:** check obelus-8hxp, which states the compatibility rule for wire fields.

## Acceptance criteria

- [ ] The protocol version is bumped once, and an old client or daemon is refused with the existing version-mismatch error.
- [ ] No `Session*` / `session` identifier, wire field, URL or store path remains for the case concept. The `rg` check lists only unrelated uses (e.g. gpui or test "session" in another sense, each justified).
- [ ] The wire carries `verdict`; no `decision` field or `Decision` type remains, and stored rulings and `decided_at` round-trip.
- [ ] obelusd migrates an existing store's session directories and records on first start, and a test covers the migration from a v-previous fixture.
- [ ] `Subject::Document` is used, and `obelus annotate` still files one.
- [ ] The sidebar shows "Decided".
- [ ] `requesting-user-review` and other skills read the new JSON (`verdict`, case ids, `obelus://case/`).
- [ ] obelus-xg4t is completed by this change.
- [ ] Validation passes, and UI scenarios show the new copy.


## Related beans

- Settles obelus-xg4t.
- Lands after obelus-cfei (protocol module paths) and obelus-30ne (docket rename), so the rename hits each path once.
- See obelus-8hxp for the wire compatibility rule.
