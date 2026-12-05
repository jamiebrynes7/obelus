---
# obelus-3zeb
title: File an annotate doc with its local images as attachments
status: todo
type: task
created_at: 2026-12-05T18:45:17Z
updated_at: 2026-12-05T18:45:17Z
parent: obelus-mf3m
---

**Spec:** `docs/specs/2026-12-05-image-region-comments.md` — §What gets captured, §Attachments, §Filing: create, attach, commit, §Store, §Protocol

## What to build

An agent runs `obelus annotate` on a markdown doc that references local images, and the session is filed with each image's bytes as an attachment. Filing goes create (declaring the attachments) → attach per image → commit, on one connection. A session with attachments is staged and invisible until commit, and dies with its connection. A doc without local images files exactly as today. The app shows nothing new yet.

## Acceptance criteria

- [ ] Filing a doc with relative, absolute, percent-encoded and repeated local image references yields a session whose `get` lists each distinct reference once, as `{name, kind: image, width, height}`
- [ ] `attachment {id, name}` returns the image's kind and its exact bytes, and an unknown name is `malformed_request`
- [ ] A local reference that is missing, unreadable, not PNG/JPEG/GIF/WebP (SVG included), or too large for one `attach` line makes `obelus annotate` exit 1 listing every bad reference with its reason, and nothing is filed
- [ ] Remote references (any URL scheme) are not captured and do not refuse the filing
- [ ] Before `commit`, a staged session is absent from `list`, `subscribe`'s reply and events. After `commit`, subscribers get a `created` event
- [ ] Closing the connection before `commit` discards the staged session, and a staging entry left on disk is discarded at startup
- [ ] `attach`/`commit` from another connection, or for an unknown or committed id, is `unknown_session`. An undeclared name, a duplicate attach, bytes that don't match the kind, or `commit` with attachments missing is `malformed_request`
- [ ] A review `create` that declares attachments is `malformed_request`
- [ ] Attachments survive an obelusd restart, and a session whose manifest is unreadable or names a missing file is logged and skipped at startup
- [ ] The protocol version is 4

## Constraints

- `session.json` and its format version are unchanged; sessions filed before this load with no attachments.
- Every store write stays atomic.

## Notes

- `imagesize` is a new workspace dependency, used by both obelusd and the CLI.
- The CLI finds image references with the workspace's `markdown` crate, the parser the app uses.
