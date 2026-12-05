---
# obelus-bfxs
title: Give a review description's accessible name its plain text, not its markdown
status: todo
type: task
created_at: 2026-12-05T13:50:06Z
updated_at: 2026-12-05T13:50:06Z
---

Spawned by obelus-1ojf (ontological review). `ReviewDescription.text` (ui/shown_content.rs) is both the aria label (ui/review_description.rs, `.aria_label(description.text.clone())`) and the markdown the TextView draws. A description with `*emphasis*` or a link is read aloud with its markdown syntax, while find searches the rendered form — the same 'text means two things' split obelus-1ojf resolved for doc blocks with `Block.accessible_name`.

- [ ] Name the description's markdown for what it is, and give it an accessible name flattened to plain text
- [ ] A test pins the description's label
