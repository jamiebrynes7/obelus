---
# obelus-h788
title: Decide how obelus annotate treats query, fragment and protocol-relative image references
status: draft
type: task
priority: low
created_at: 2026-12-06T00:00:41Z
updated_at: 2026-12-06T00:00:41Z
parent: obelus-mf3m
---

Raised in review of obelus-3zeb.

Per the spec, a local image reference is a percent-decoded path. That makes annotate refuse some common forms:
- `img.png?raw=true` and `img.png#gh-dark-mode-only` (common in GitHub docs) are reported missing
- `//host/a.png` has no scheme, so it counts as local and is reported as a missing absolute path
- `![x]()` resolves to the doc's directory and is reported unreadable (is a directory)

Decide whether to strip the query/fragment, treat `//` as remote, and give an empty destination a clearer reason. Pin the decision with tests in obelus-protocol's image_references and the CLI's local_images.
