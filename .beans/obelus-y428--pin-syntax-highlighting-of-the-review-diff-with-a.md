---
# obelus-y428
title: Pin syntax highlighting of the review diff with a test
status: todo
type: task
created_at: 2026-11-30T23:58:42Z
updated_at: 2026-11-30T23:58:42Z
---

Spawned by obelus-0axh. The diff is highlighted through gpui-kit's `syntect` feature (root Cargo.toml), but nothing fails if that feature is dropped: highlighting is checked by eye only. Find something gpui-kit exposes once a file's presentation is ready (highlight runs on a `src/queue.rs` row of tests/fixtures/two-files.patch) and assert on it.

- [ ] A committed test fails when the syntect feature is removed
