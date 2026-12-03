---
# obelus-rmfc
title: As a reviewer, I want Cmd+F to search the open diff or document
status: todo
type: feature
priority: normal
created_at: 2026-12-03T20:57:34Z
updated_at: 2026-12-03T20:57:34Z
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
- [ ] Cmd+F opens a find bar over the open diff or document and focuses it
- [ ] Matches are highlighted and the current one is scrolled into view
- [ ] Next and previous step through matches, with a "n of m" count
- [ ] Escape closes the bar and clears the highlights
- [ ] Works for both review and annotate sessions, open and done
- [ ] The spec describes it
- [ ] Tests and a UI scenario cover finding in a diff and in a document
