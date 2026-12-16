---
# obelus-3fr7
title: Read raw HTML aloud the way TextView draws it
status: todo
type: task
priority: low
created_at: 2026-12-16T15:19:06Z
updated_at: 2026-12-16T15:19:06Z
---

Spawned by obelus-59l9. `text_of_raw_html` (crates/obelus-app/src/content/raw_html.rs) gives raw HTML its accessible name by stripping tags by hand. TextView draws raw HTML through html5ever (gpui-base 0.13, src/text/format/html.rs), and the two still disagree:

- entities are read literally (`&amp;` rather than `&`), though mdast already decodes them in markdown text
- adjacent block elements run together (`<p>a</p><p>b</p>`, `<td>a</td><td>b</td>` read as "ab")
- `<br>` joins the words either side of it
- `<img alt="logo">` reads as nothing, though a markdown image reads as its alt

At obelus-59l9 the user chose to keep the stripper approximate rather than add html5ever and markup5ever_rcdom as direct dependencies. They are already in Cargo.lock through gpui-base, so taking them on is the way to close every gap at once.

- [ ] Decide between deriving the text from html5ever and extending the stripper
- [ ] Each divergence above is pinned by a test
