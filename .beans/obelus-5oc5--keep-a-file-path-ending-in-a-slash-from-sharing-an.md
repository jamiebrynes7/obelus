---
# obelus-5oc5
title: Keep a file path ending in a slash from sharing an id with a folder in the file tree
status: todo
type: bug
priority: low
created_at: 2026-12-09T17:16:44Z
updated_at: 2026-12-09T17:16:44Z
---

Pre-existing, found by obelus-182c's ontological review. A diff file whose path ends in '/' (e.g. `a/`) becomes a file row with id `a/`, the same id as the folder `a` (`{prefix}{name}/`) when `a/b.rs` is also in the patch. Duplicate TreeItem ids can send TreeState::index_of (used by the filter to keep the selection) to the wrong row. Confirm whether the patch parser can produce such a path, and if so give file and folder ids disjoint shapes.
