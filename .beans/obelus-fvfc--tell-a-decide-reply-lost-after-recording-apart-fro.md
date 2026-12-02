---
# obelus-fvfc
title: Tell a decide reply lost after recording apart from a decision that was not recorded
status: todo
type: task
created_at: 2026-12-02T09:06:26Z
updated_at: 2026-12-02T09:06:26Z
---

Spawned by obelus-k8lt (code review suggestions 2 and 3).

When obelusd records a decision but the reply never reaches the app (the socket drops after the write), the decision bar says "The decision was not recorded." A retry then fails with `already_decided`. Things correct themselves once the decided event or a resubscribe takes the session out of pending, but the message is wrong until then.

- [ ] Treat an `already_decided` rejection from `Link::decide` as `Submission::Recorded`, or word the alert so it does not claim the decision is lost
- [ ] Pin with a test: when a decided event arrives before the decide reply, the reply outcome is dropped and no not-recorded alert appears for the next session
