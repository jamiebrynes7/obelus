---
# obelus-lant
title: Report the actually-staged verdict when a staged-verdict assertion fails
status: todo
type: task
priority: low
created_at: 2026-12-05T13:29:23Z
updated_at: 2026-12-05T13:29:23Z
---

Spawned by obelus-sqwh (code review suggestion).

decide_session.rs now asserts `assert!(is_verdict_staged(window, Verdict::Approved))`, which on failure names only the expected verdict, not the one actually staged (or that the decide button is missing). The old `assert_eq!` on the label showed the actual value.

- [ ] Add `staged_verdict(window) -> Option<Verdict>` to obelus_app::test_support (mapping the decide button's label back through verdict_action over every Verdict variant — needs a way to enumerate Verdict)
- [ ] Build is_verdict_staged on it, and have decide_session.rs assert_eq! against Some(Verdict::…)
