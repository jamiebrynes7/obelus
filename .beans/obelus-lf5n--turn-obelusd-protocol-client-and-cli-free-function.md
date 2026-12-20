---
# obelus-lf5n
title: Turn obelusd, protocol, client and CLI free functions into methods and types
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:56Z
updated_at: 2026-12-20T10:20:13Z
parent: obelus-04d3
---

Audit §1a, §1b, §1d, §7 and Part 2, Part 3 step 4, for obelusd, obelus-protocol, obelus-client and the CLI.

## Scope

- **obelusd:**
  - A `SessionDir(PathBuf)` type owns the on-disk layout. It replaces about 12 free fns taking `session_dir: &Path` and the file-name constants (`store/loading.rs`, `store/mod.rs:44-57/649-665`). Rename it `CaseDir` if the protocol bump has landed by then.
  - `NewSession::validate()` replaces the 4 `unfileable_*` fns, and `StoreError::into_response` replaces `failure` / `malformed` / `unknown_session` (`connection/handler.rs:146-216`). Fold the 7× "clone id / off_the_runtime / match / failure(format!(..))" block (`handler.rs:57-133`) and the 5 inline `Response::Error`s.
  - A private `Center` newtype carries the five free fns over `UNUserNotificationCenter` (`notification_center.rs:187-255`).
  - `Notification::session_id()` ends the double match in `notifier.rs:41-50`.
  - Inline `too_large`, `notifier`, `route_clicks` and `stored_session_id`.
  - Replace the manual-match `.map_err(..)?` at `instance.rs:29` and `store/mod.rs:372/426`.
  - `StrayStaging::recognise` returns `Option`; share create_new + write + sync between `write_staged_file` and `stage_file_and_link`.
  - One generic versioned-record helper replaces the boilerplate written out 3 times (`records.rs`, `decision_record.rs`, `attachment_manifest.rs`).
  - One definition of the request-size-limit message, shared with the client.
- **obelus-protocol:** `From` replaces `SessionUrl::of(id)`. The private helpers in `diff_stat.rs:12-38` move away from between the `DiffStat` struct and its `impl`.
- **obelus-client:**
  - `ClientError::unexpected` replaces the free `unexpected()`.
  - `ReplyTimeout` becomes `Option<Duration>`.
  - Split `ClientError::Unreachable` into `NotRunning` / `Unreachable`, and rename `means_daemon_gone` → `is_daemon_gone`.
- **CLI:**
  - `LocalImage::read` replaces the free image-reading fns.
  - A monotonic `Deadline` type built on `Instant` replaces the deadline arithmetic in `commands/wait.rs:40-72`.
  - `#[derive(Args)] struct ReviewArgs` with `fn patch_source(self)` replaces `patch_source` and its `unreachable!`.
  - `parse_title` and the `SessionId` parsing become clap `value_parser`s.
  - Inline `report` and the `IMAGE` const.
  - Flatten the `Output` nesting; `Filed.id` becomes a typed id.
  - `ExitCode` becomes `#[repr(u8)]`, and its test asserts literal numbers.
  - `Failure::Usage(String)` becomes a typed error. This is obelus-kbkk (now parented here); settle its name there.
  - Drop the mixed `pub mod` / `mod` in the binary crate.

## Acceptance criteria

- [ ] `SessionDir` (or `CaseDir`) owns every path under a stored case; no free fn takes `session_dir: &Path`.
- [ ] `NewSession::validate` and `StoreError::into_response` exist; `handler.rs` holds no repeated match block.
- [ ] Notification-center calls go through `Center` methods.
- [ ] `Deadline`, `ReviewArgs`, `LocalImage::read` and `ClientError::unexpected` exist; `ReplyTimeout` is gone.
- [ ] obelus-kbkk is completed, or explicitly left with a reason.
- [ ] Validation passes.


## Related beans

obelus-kbkk (Failure::Usage), obelus-vfsc (shared logging, see obelus-3h9t).
