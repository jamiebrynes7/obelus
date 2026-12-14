---
# obelus-3zeb
title: File an annotate doc with its local images as attachments
status: completed
type: task
priority: normal
created_at: 2026-12-05T18:45:17Z
updated_at: 2026-12-06T00:00:50Z
parent: obelus-mf3m
---

**Spec:** `docs/specs/2026-12-05-image-region-comments.md` — §What gets captured, §Attachments, §Filing: create, attach, commit, §Store, §Protocol

## What to build

An agent runs `obelus annotate` on a markdown doc that references local images, and the session is filed with each image's bytes as an attachment. Filing goes create (declaring the attachments) → attach per image → commit, on one connection. A session with attachments is staged and invisible until commit, and dies with its connection. A doc without local images files exactly as today. The app shows nothing new yet.

## Acceptance criteria

- [x] Filing a doc with relative, absolute, percent-encoded and repeated local image references yields a session whose `get` lists each distinct reference once, as `{name, kind: image, width, height}`
- [x] `attachment {id, name}` returns the image's kind and its exact bytes, and an unknown name is `malformed_request`
- [x] A local reference that is missing, unreadable, not PNG/JPEG/GIF/WebP (SVG included), or too large for one `attach` line makes `obelus annotate` exit 1 listing every bad reference with its reason, and nothing is filed
- [x] Remote references (any URL scheme) are not captured and do not refuse the filing
- [x] Before `commit`, a staged session is absent from `list`, `subscribe`'s reply and events. After `commit`, subscribers get a `created` event
- [x] Closing the connection before `commit` discards the staged session, and a staging entry left on disk is discarded at startup
- [x] `attach`/`commit` from another connection, or for an unknown or committed id, is `unknown_session`. An undeclared name, a duplicate attach, bytes that don't match the kind, or `commit` with attachments missing is `malformed_request`
- [x] A review `create` that declares attachments is `malformed_request`
- [x] Attachments survive an obelusd restart, and a session whose manifest is unreadable or names a missing file is logged and skipped at startup
- [x] The protocol version is 4

## Constraints

- `session.json` and its format version are unchanged; sessions filed before this load with no attachments.
- Every store write stays atomic.

## Notes

- `imagesize` is a new workspace dependency, used by both obelusd and the CLI.
- The CLI finds image references with the workspace's `markdown` crate, the parser the app uses.

## Summary of Changes

- **obelus-protocol** (protocol v4):
  - attachment.rs: AttachmentKind, AttachmentDeclaration, the {name, kind, width, height} Attachment, base64 AttachmentData, and AttachmentDetails::inspect (imagesize, PNG/JPEG/GIF/WebP only), used by both the CLI and obelusd.
  - New fields NewSession.attachments and Session.attachments. New requests attach/commit/attachment, answered with attached/committed/attachment.
  - image_references.rs: local_image_references and is_remote_image_reference, so the app can share the same rule for deriving names.
- **obelusd**:
  - A create that declares attachments stages the session as a live .staging-<id> directory (StagedDirectory in staging.rs, which replaces write_directory_atomically). The store keys declarations by name and refuses a duplicate.
  - attach checks the bytes and writes attachments/<n>. commit writes attachments.json last, then renames the directory into place and announces created.
  - Each connection tracks the ids it staged, answers unknown_session to any other connection, and discards what it still holds when it closes. The existing startup sweep removes a staging entry left by a crash.
  - Sessions load their manifest at startup. An unreadable manifest, a misplaced file path or a missing attachment file skips the session.
- **obelus-client**: attach, commit and attachment.
- **obelus annotate**:
  - Finds image references with the shared finder, resolves each relative to the doc's directory (percent-decoded), and checks every one before filing: missing, unreadable, unsupported format, or too large for one attach line.
  - Lists every bad reference and exits 1. Otherwise files with create → attach × n → commit.
- New workspace dependencies: base64, and imagesize (only the png/jpeg/gif/webp features).

Follow-ups: obelus-w7pp (attachment I/O outside the store lock), obelus-h788 (query/fragment/protocol-relative references), obelus-c8i9 (classify CLI exit codes in failure.rs).
