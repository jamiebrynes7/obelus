---
# obelus-04d3
title: Clean up code organization after the 2026-12-20 audit
status: todo
type: epic
created_at: 2026-12-20T10:16:46Z
updated_at: 2026-12-20T10:16:46Z
---

Act on the code organization and style audit of 2026-12-20 (reviewed in obelus as ob-7k0sxj; working copy at /tmp/obelus-audit/code-organization-audit.md, Part 3 "Suggested order of work"). The aim is a codebase where items live on the types they belong to, modules are nested by concern rather than flat, nothing is re-exported, `_` names are not comments in disguise, and obelus-app's domain logic is separate from its presentation.

## Decisions made on the audit

- **No facades.** Every `pub use` goes (audit §3); an item is reached at the path of the module that defines it.
- **Lint ratchet.** obelus-s0e1 (separate change) lands the ast-grep rules `no-reexport`, `underscore-name-one-word` and `no-sibling-test-module`, each with an `ignores:` list of today's offending files, plus `docs/code-style.md`. Every cleanup task here deletes the entries for the files it fixes from those `ignores:` lists, so the lists only shrink. The epic is done when they are empty.
- **Domain/presentation split by crate.** obelus-app's domain moves into a new crate, `obelus-core`, with no gpui dependency, so Cargo enforces the split; it replaces the `no-gpui-in-view-models` ast-grep rule. Draft text follows the audit's option (a): the domain owns the `String`, a ui-side `DraftEditors` (built with `DraftEditors::new`) owns the textarea entities.
- **Vocabulary** (recorded in `docs/vocabulary.md` by obelus-s0e1):
  - queue → **docket** everywhere, UI copy included.
  - session → **case** everywhere (`CaseId`, wire, store directories, `obelus://case/<id>`, CLI JSON, skills).
  - The wire field `decision` → **verdict**.
  - **Decision** collapses into **Ruling**: Verdict is the outcome; Ruling = verdict + comment + annotations, both sent and stored; the case carries `decided_at`. A case is **pending** or **decided**.
  - The second subject is a **document** (the CLI verb stays `obelus annotate`).
  - `DecisionDraft` → **RulingDraft**.
  - An **annotation** is the anchored record and its text is its comment; UI copy says annotations.
  - The case rename, the verdict field, the Ruling collapse and the document subject ship in one protocol bump.

## Order

Shared constructors and test support, the `_` sweep and re-export removal can start once obelus-s0e1 lands. Methods over free fns come before the obelus-core extraction, which comes before the module restructure. UI de-dup comes last. The renames land against `docs/vocabulary.md`. Blocked-by edges on the children encode this order.
