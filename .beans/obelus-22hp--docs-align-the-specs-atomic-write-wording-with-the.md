---
# obelus-22hp
title: 'docs: align the spec''s atomic-write wording with the store''s staging'
status: todo
type: task
priority: low
created_at: 2026-12-01T12:34:12Z
updated_at: 2026-12-01T12:34:12Z
---

Spawned by obelus-btp1 (ontological review, pre-existing).

The spec says every write is 'write a temp file in the same directory, then rename' (Store) and talks about 'stray temp files' (Error handling). The code calls these staging entries (`.staging-*`, crates/obelusd/src/store/staging.rs), and `decision.json` is committed with a hard link, not a rename, so it never overwrites an existing decision.

- [ ] Say 'staging' in the spec where it means the store's staging entries
- [ ] Describe the decision write as staged then hard-linked
