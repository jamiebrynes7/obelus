---
# obelus-h788
title: Decide how obelus annotate treats query, fragment and protocol-relative image references
status: completed
type: task
priority: low
created_at: 2026-12-06T00:00:41Z
updated_at: 2026-12-06T17:00:26Z
parent: obelus-mf3m
---

Raised in review of obelus-3zeb.

Per the spec, a local image reference is a percent-decoded path. That makes annotate refuse some common forms:
- `img.png?raw=true` and `img.png#gh-dark-mode-only` (common in GitHub docs) are reported missing
- `//host/a.png` has no scheme, so it counts as local and is reported as a missing absolute path
- `![x]()` resolves to the doc's directory and is reported unreadable (is a directory)

Decide whether to strip the query/fragment, treat `//` as remote, and give an empty destination a clearer reason. Pin the decision with tests in obelus-protocol's image_references and the CLI's local_images.

## Decision

Follow URL semantics, as markdown renderers do (CommonMark destinations are URLs resolved against the doc):
- A local reference's query (`?…`) and fragment (`#…`) are not part of its path: drop them before percent-decoding to find the file. The attachment keeps the reference as written, so the app matches it unchanged. A file whose name contains ? or # is referenced percent-encoded (%3F, %23).
- A reference starting with `//` (protocol-relative) is remote.
- An empty destination is refused with its own reason, `empty image path`, not resolved to the doc's directory.

## Todo
- [x] is_remote_image_reference treats `//` as remote, with tests in image_references
- [x] local_images strips query/fragment before decoding, with tests
- [x] local_images refuses an empty destination with a clear reason, with tests
- [x] Spec updated

## Summary of Changes

Image references follow URL semantics, as markdown renderers do:
- is_remote_image_reference treats a `//` (protocol-relative) reference as remote, so the CLI skips it and the app shows its alt text.
- local_images drops a reference's query and fragment before percent-decoding to find its file; the attachment keeps the reference as written as its name, so the app needed no change. `%3F`/`%23` reach a file whose name holds ? or #.
- A reference with no path (``, `?raw=true`, `#top`) is refused as an `empty image path` instead of resolving to the doc's directory.
- Tests in image_references, local_images and the CLI annotate tests pin each case; the spec records the rules and that different spellings of one file are separate attachments.

Follow-up: obelus-5r9b (move reading a local reference's path into obelus-protocol).
