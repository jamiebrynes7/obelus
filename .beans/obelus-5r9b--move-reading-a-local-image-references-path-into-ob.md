---
# obelus-5r9b
title: Move reading a local image reference's path into obelus-protocol's image_references
status: todo
type: task
priority: low
created_at: 2026-12-06T16:59:54Z
updated_at: 2026-12-20T10:20:33Z
---

Raised by the ontological review of obelus-h788 (Entrenched).

Reading an image reference as a URL is split across two crates: obelus-protocol's is_remote_image_reference decides scheme and `//`, while the CLI's local_images drops the query/fragment and refuses an empty path. local_image_references still lists `""`, `#top` and `?x` as local, and the CLI then rejects them.

Nothing breaks today. Do this when a second consumer needs the file a local reference names (e.g. the app): move the encoded path of a local reference (without_query_or_fragment plus the empty check) next to is_remote_image_reference, leaving the CLI with decoding and file I/O.


## Update (2026-12-20)

obelus-cfei (epic obelus-04d3) moves `local_image_references` out of obelus-protocol into the CLI, its only consumer. Revisit this bean's direction against wherever that leaves `is_remote_image_reference`.
