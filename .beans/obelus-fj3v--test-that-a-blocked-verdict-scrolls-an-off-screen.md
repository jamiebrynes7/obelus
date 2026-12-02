---
# obelus-fj3v
title: Test that a blocked verdict scrolls an off-screen unsaved comment into view
status: todo
type: task
created_at: 2026-12-02T19:53:36Z
updated_at: 2026-12-02T19:53:36Z
parent: obelus-255b
---

Deferred from obelus-kmox code review. reveal_annotation calls DiffState::scroll_to_line on the anchor's last line, but the socket.patch fixture fits on screen so no test fails if the scroll is removed. Also check the card below the line actually ends up visible, and decide whether the revealed comment should be the first in diff order rather than creation order.
