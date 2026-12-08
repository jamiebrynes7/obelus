---
# obelus-l71v
title: Check VoiceOver reads a table of contents entry and its Commented mark
status: todo
type: task
created_at: 2026-12-08T22:01:14Z
updated_at: 2026-12-08T22:01:14Z
parent: obelus-255b
---

Follow-up from obelus-r3lb's ontological review.

obelus-r3lb found that gpui-pre only creates an accessibility node for an element with a role (gpui-pre-0.3.15 src/element.rs, the `a11y_role()` branch in prepaint), so an `aria_label` on an unroled div never reaches VoiceOver.

The table of contents (crates/obelus-app/src/ui/table_of_contents.rs) has the same shape twice:
- `commented_section_mark` is an unroled div with `aria_label("Commented")` inside the entry.
- `contents_entry` is a gpui-component `ListItem` with `.accessibility_label(title)`; `ListItem` sets no role (gpui-component-0.12.0 src/list/list_item.rs), so that label may be lost too unless an enclosing list gives the row a role.

Check what the accessibility tree actually holds for a contents entry (`find_all_by_role` in a test). If the entry or its mark is not exposed, give the entry a role and fold "commented" into its label, as obelus-r3lb did for file tree rows ("connect.rs, renamed from …").

## Acceptance
- [ ] A table of contents entry is exposed to VoiceOver with its title, and says when its section is commented
