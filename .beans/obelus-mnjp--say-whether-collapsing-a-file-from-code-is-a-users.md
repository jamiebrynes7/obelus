---
# obelus-mnjp
title: Say whether collapsing a file from code is a user's collapse
status: todo
type: task
priority: low
created_at: 2026-12-17T23:36:30Z
updated_at: 2026-12-17T23:36:30Z
---

Spawned by obelus-jvvt's ontology review (pre-existing).

Since obelus-jvvt, a click on a file header collapses through `DiffState::toggle_file_collapsed`. That emits `DiffEvent::FileCollapsed`/`FileExpanded` and scrolls the collapsed header into view. Ticking a file's Reviewed box collapses it through `set_files_collapsed` → `set_file_collapsed` (`crates/obelus-app/src/ui/window.rs`), which does neither. Nothing in `DiffState`'s API says which path stands for a user's action. Nothing listens to the events yet, so nothing breaks today.

- [ ] Decide whether the Reviewed tick is a user collapse (events and scroll) or a collapse set from code
- [ ] Name or document the two paths accordingly, with a test
