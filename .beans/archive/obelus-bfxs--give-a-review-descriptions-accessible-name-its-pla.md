---
# obelus-bfxs
title: Give a review description's accessible name its plain text, not its markdown
status: completed
type: task
priority: normal
created_at: 2026-12-05T13:50:06Z
updated_at: 2026-12-15T18:00:14Z
---

Spawned by obelus-1ojf (ontological review). `ReviewDescription.text` (ui/shown_content.rs) is both the aria label (ui/review_description.rs, `.aria_label(description.text.clone())`) and the markdown the TextView draws. A description with `*emphasis*` or a link is read aloud with its markdown syntax, while find searches the rendered form — the same 'text means two things' split obelus-1ojf resolved for doc blocks with `Block.accessible_name`.

- [x] Name the description's markdown for what it is, and give it an accessible name flattened to plain text
- [x] A test pins the description's label

## Summary of Changes

`ReviewDescription` now keeps its `markdown` (what TextView draws) apart from its `accessible_name` (the aria label). The accessible name is the markdown flattened to plain text by the new `content::markdown_as_plain_text`, which reuses the same `plain_text` that gives `Block.accessible_name` its meaning. Both fields are private and set together in `ReviewDescription::expanded`, so the label can't drift away from the markdown. The `to_mdast(..).expect(..)` call that was repeated in markdown.rs, doc_image.rs and markdown_table.rs is now one `parsed` helper. A unit test pins the label for emphasis, a reference link, a rule and a list, and the integration tests read the label of a description with emphasis around inline code.

Follow-ups: obelus-59l9, obelus-ep3j, obelus-24o1
