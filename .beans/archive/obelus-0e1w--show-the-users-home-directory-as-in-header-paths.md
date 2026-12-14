---
# obelus-0e1w
title: Show the user's home directory as ~ in header paths
status: completed
type: task
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T16:50:06Z
parent: obelus-255b
---

From the e2e pass. Paths shown in the session header should be normalized for display, e.g. the user's home directory shows as '~/'.

## Summary of Changes

The session header now shows the group with the user's home directory abbreviated to ~ (for example ~/repos/alpha). Paths outside the home directory are shown unchanged. The display logic is the pure display_path(path, user_home) function in ui/session_labels.rs, and its unit tests cover home itself, a trailing slash, a sibling directory that shares the home prefix (/Users/joanna under /Users/jo), and an empty or relative home. HOME is read once at startup through the new obelus_protocol::user_home(), which follows the same rule as Home::resolve: an empty value counts as unset. It reaches the header through Config::user_home, ObelusApp and QueueWindow. An integration test in decide_session.rs checks that the header shows ~/repos/beta. Follow-up: obelus-5t05.
