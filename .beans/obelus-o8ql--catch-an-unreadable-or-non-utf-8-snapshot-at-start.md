---
# obelus-o8ql
title: Catch an unreadable or non-UTF-8 snapshot at startup, not on every get
status: todo
type: task
priority: low
created_at: 2026-12-02T13:41:02Z
updated_at: 2026-12-02T13:41:02Z
parent: obelus-255b
---

Follow-up from obelus-7wp4 code review. Startup now skips a session whose snapshot file is missing or not a file, but only checks metadata. A snapshot that is present but unreadable (permissions) or not valid UTF-8 is still indexed and then fails every Store::get with a storage error. Decide whether startup should be the single point where corrupt sessions are caught (read and validate the snapshot at open) or whether the cost of reading every snapshot at startup outweighs it.

- [ ] Decide whether to validate snapshot readability at startup
- [ ] If so, skip such sessions as corrupt and cover it with a store test
