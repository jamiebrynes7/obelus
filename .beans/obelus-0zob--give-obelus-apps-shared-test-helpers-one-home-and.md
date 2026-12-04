---
# obelus-0zob
title: Give obelus-app's shared test helpers one home and scope the CLI's listed check
status: todo
type: task
created_at: 2026-12-04T22:01:15Z
updated_at: 2026-12-04T22:01:15Z
---

Spawned by obelus-lycm (ontological review).

Shared obelus-app test helpers now live in two places: crates/obelus-app/tests/listed_sessions/mod.rs (obelus-app tests only) and `obelus_app::test_support` (feature test-support, reachable from other crates). Meanwhile crates/obelus/tests/cli/decide_in_app.rs `listed()` still counts every Role::ListItem in the window, the unscoped check obelus-u9f8 (41ab35d) replaced in obelus-app because markdown list blocks are ListItems too.

A pub fn in test_support does not trip the per-binary dead_code lint that made 41ab35d avoid an is_listed helper.

- [ ] Move `listed_titles` into `obelus_app::test_support` and delete tests/listed_sessions
- [ ] decide_in_app's listed check uses the sidebar-scoped query
