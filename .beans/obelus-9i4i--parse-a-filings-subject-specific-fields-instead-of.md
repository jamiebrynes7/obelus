---
# obelus-9i4i
title: Parse a filing's subject-specific fields instead of validating them
status: todo
type: task
priority: normal
created_at: 2026-12-26T18:25:24Z
updated_at: 2026-12-26T18:52:40Z
parent: obelus-04d3
blocked_by:
    - obelus-4r5u
---

Spawned by obelus-lf5n. The user asked for parse-don't-validate on `NewSession`. obelus-lf5n made the description a non-blank `Description` type, but `NewSession::validate` (crates/obelus-protocol/src/session.rs) still checks two shape rules at runtime: only a review carries a description, and a review carries no attachments. Both go away if the wire shape carries them per subject.

The user wants parse-don't-validate everywhere, not only here: wherever the protocol or obelusd checks a value's shape after building it, the type should make the bad value unrepresentable instead.

- [ ] Move `description` into the review subject and `attachments` into the document subject (`Subject::Review { description }`, `Subject::Annotate`/Document `{ path, attachments }`), so a filing that breaks either rule cannot be built or decoded
- [ ] Delete `NewSession::validate`, `UnfileableSession` and `StoreError::Unfileable`; the connection tests for both rules expect a decode-time `malformed_request`
- [ ] Sweep the protocol and obelusd for the remaining validate-after-construction checks (e.g. `StoreError::DeclaredTwice` for duplicate attachment declarations, which a name-keyed map on the wire would rule out) and turn each into a parsed type or file it
- [ ] Ship it in the obelus-4r5u protocol bump (one version bump), updating the CLI, obelus-app, the store records and the spec

Blocked by obelus-4r5u so the wire changes land in one bump.
