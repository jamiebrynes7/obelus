---
# obelus-zhdv
title: Agree on one description of a file's change between the file tree and the file header
status: todo
type: task
priority: low
created_at: 2026-12-17T23:36:30Z
updated_at: 2026-12-17T23:36:30Z
---

Spawned by obelus-jvvt's ontology review (pre-existing).

obelus-app's `FileChange` (`crates/obelus-app/src/ui/file_change.rs`, with its own `{from} → {path}` name and change colours) and obelus-diff's `DiffFileStatus` with the file header's status labels (`status_label` in `crates/obelus-diff/src/lib.rs`) describe the same thing separately. The file tree shows one and the file header shows the other, so they can say different things about the same file. Not covered by obelus-msfm, which is about how files are counted.

- [ ] Decide which owns a file's change kind, name and label
- [ ] Make the file tree and the file header read from it
