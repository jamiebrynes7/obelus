---
# obelus-msfm
title: Agree on what counts as one file of a review
status: todo
type: task
priority: low
created_at: 2026-12-05T11:29:02Z
updated_at: 2026-12-05T11:29:02Z
---

Spawned by obelus-ukbu's ontological review (pre-existing).

Two answers to 'how many files does this review have' coexist: DiffStat.files (protocol, shown in the sidebar) and ReviewDiff::file_paths count patch entries (one per diff --git header), while FileChanges and the file tree count distinct paths. They disagree when one patch deletes and re-adds the same path. obelus-ukbu's 'N / M reviewed' counts distinct paths to match the file tree beside it, so the sidebar can now say a different number of files than the tree's progress.

## Todo
- [ ] Decide whether a file of a review is a path or a patch entry
- [ ] Make DiffStat.files and the app's counts agree, with a test on a delete-and-re-add patch
