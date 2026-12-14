---
# obelus-rmfc
title: As a reviewer, I want Cmd+F to search the open diff or document
status: completed
type: feature
priority: normal
created_at: 2026-12-03T20:57:34Z
updated_at: 2026-12-05T13:34:23Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

Cmd+F opens a find bar for the open session, searching its content: the diff's lines for a review, the rendered document for an annotate session. Matches are highlighted, the current match is scrolled into view, Enter / Shift+Enter (and Cmd+G / Cmd+Shift+G) step through them, the bar shows "n of m", and Escape closes it and clears the highlights. Nothing binds Cmd+F in obelus-app today.

Settle with the user while designing it:
- for a diff: whether search covers both sides in split view, and whether it looks inside folded context lines;
- for markdown: whether it matches the rendered text or the source;
- case sensitivity, and whether a match inside a collapsed or virtualized region (see obelus-lz5c) is expanded or scrolled to;
- how it relates to the file tree filter (obelus-oa19), which narrows files by name rather than searching content.

The diff and markdown views may come from gpui-kit components; if they can't highlight arbitrary text ranges, decide with the user whether to add that upstream.

Update the spec with the find bar.

## Acceptance
- [x] Cmd+F opens a find bar over the open diff or document and focuses it
- [x] Matches are highlighted and the current one is scrolled into view
- [x] Next and previous step through matches, with a "n of m" count
- [x] Escape closes the bar and clears the highlights
- [x] Works for both review and annotate sessions, open and done
- [x] The spec describes it
- [x] Tests and a UI scenario cover finding in a diff and in a document

## Decisions (settled with the user, 2026-12-05)

- Diff: search every line the patch carries, both sides, in unified and split, including folded context and files collapsed as reviewed; stepping to a hidden match unfolds/expands it.
- Markdown: match the rendered text, not the source.
- Case: an Aa toggle in the bar, case-insensitive by default.
- Extent: diff lines / document text only (no comment cards, description or overall comment); independent of the file-tree name filter, which only narrows the tree.
- gpui-kit already highlights arbitrary ranges (Diff::span_highlights, TextViewState::set_range_highlights), so no upstream change.

- Typing (not only stepping) jumps to the first match and unfolds as an editor does; unfolded context and expanded reviewed files stay open (settled with the user after review).

## Summary of Changes

- Cmd+F opens a find bar (ui/find_bar.rs) under the header with the field focused: search field with an Aa match-case button inside, "n of m" count, previous/next, close. Enter/Shift-Enter and Cmd+G/Cmd+Shift+G step with wrap; Escape or close clears highlights and returns focus to the window. It stays open across session switches, finding again, and closes once no session is open.
- FindQuery/MatchCase (ui/find_query.rs) find non-overlapping, char-boundary byte ranges, ignoring case by default; Matches/MatchCount/FindDirection/Findable/MatchColors (ui/matches.rs) hold the result set and the current match.
- ReviewDiff finds over DiffFile::source_lines (both sides, folded context, reviewed files), paints Diff::span_highlights and reveals with DiffState::scroll_to_line.
- ShownDoc moves to ui/shown_doc.rs with private fields; each block renders from a kept TextViewState so find can search its rendered text, set range highlights, and reveal through TextView::on_reveal into the doc's scroll handle.
- QueueWindow owns a focus handle with the QueueWindow key context and refocuses itself when the focused element goes away, so window shortcuts keep working.
- Spec gains the Find bar entry; tests/find.rs (13 tests), unit tests, and 7 find UI scenarios.

Follow-ups: obelus-1ojf, obelus-e4w9.
