---
# obelus-cdi6
title: Classify a session snapshot in one place
status: todo
type: task
priority: low
created_at: 2026-12-01T12:26:20Z
updated_at: 2026-12-01T12:26:20Z
---

Spawned by obelus-qsn5. A snapshot is classified in two stages split by the gpui_kit dependency rather than by concept: `SessionContent::of` (content/open_session.rs) parses annotate snapshots into MarkdownDoc and passes review patches through raw, then `ParsedContent::parse` (ui/shown_content.rs) parses the patch. `SessionContent::Review` is now only a carrier, and a new subject kind or a change to review classification (e.g. obelus-lz5c) must touch both enums arm for arm. Consider having ui/ build `ParsedContent` straight from `&Session` and retiring `SessionContent` (or keeping it only as a test fixture).

- [ ] One function classifies a session snapshot into what the window shows
