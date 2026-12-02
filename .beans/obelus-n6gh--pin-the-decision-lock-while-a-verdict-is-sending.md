---
# obelus-n6gh
title: Pin the decision lock while a verdict is sending
status: todo
type: task
priority: low
created_at: 2026-12-02T13:45:54Z
updated_at: 2026-12-02T13:45:54Z
---

Follow-up from obelus-tdx5 review. The header's Approve split button and its verdict menu are disabled while a decision is Sending (DecisionDraft::is_editable via DropdownButton::disabled in crates/obelus-app/src/ui/session_header.rs), but no gpui test asserts it, before or after obelus-tdx5. Add a test that holds a decision in flight and asserts the `verdicts` controls report disabled until the outcome arrives.

- [ ] gpui test asserting the verdict controls are disabled while sending
