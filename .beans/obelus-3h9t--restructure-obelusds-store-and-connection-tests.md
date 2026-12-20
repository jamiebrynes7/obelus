---
# obelus-3h9t
title: Restructure obelusd's store and connection tests
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-20T10:20:13Z
parent: obelus-04d3
blocked_by:
    - obelus-lf5n
    - obelus-4r5u
---

Audit §2, §4 and Part 2 (obelusd), Part 3 step 6. Restructure obelusd's store and connection tests.

## Scope

- **`store/`:**
  - `store/mod.rs`'s ~800 lines of tests move to `store/tests.rs`.
  - `store/records/{case,ruling,attachment_manifest}.rs`, renamed after the protocol bump: today `records.rs` holds only the session record, next to `decision_record.rs`.
  - `store/attachment/` and a `CaseDir` module.
  - `staging.rs` → `atomic_fs.rs`.
  - `impl IndexedSession` moves next to its struct; it sits 600 lines away today.
- **`notification_center.rs`:** split the `Notifier` impl, the authorization plumbing and the Obj-C click delegate.
- **Logging:** move `main.rs`'s `mod logging` into the library alongside `log_format.rs`. Fold the 18-line `log_format.rs` in. obelus-vfsc, which shares the logging setup with obelus-app, is related: do it here or leave it a note.
- **Tests:**
  - `tests/connection.rs` (1291 lines, helpers interleaved) → `tests/connection/{main,support,handshake,subscribe,decide,mark,startup,attachments}.rs`.
  - The `queue.lock()` tests in `queue.rs` (by then `docket.rs`), which are really store tests, move to the store tests.
  - Drop the `#[cfg(test)] pub fn path()` on `CommittedAttachment`.

## Acceptance criteria

- [ ] `store/mod.rs` is production-only and under roughly 700 lines; the records live under `store/records/`.
- [ ] `tests/connection/` is split by area, with one `support.rs`.
- [ ] Logging lives in the library.
- [ ] No test reaches into private store state through `#[cfg(test)] pub` accessors.
- [ ] Validation passes.


## Related beans

obelus-vfsc. Blocked by obelus-4r5u, so the records are named case/ruling once.
