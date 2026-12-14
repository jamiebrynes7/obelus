---
# obelus-aa0b
title: Polish the queue window's visual density and secondary text
status: completed
type: task
priority: normal
created_at: 2026-12-02T13:09:42Z
updated_at: 2026-12-03T12:25:19Z
parent: obelus-255b
blocked_by:
    - obelus-tdx5
---

Design reference: draftmux (github.com/raine/draftmux), compared on 2026-12-02 against the `ui-scenarios` renders. None of this changes the spec.

## What to change

- [x] Type scale: body, sidebar and markdown text one step smaller, closer to native macOS density
- [x] Secondary text (group labels, paths, ages, comment anchors) consistently muted
- [x] Pending sidebar rows get a second line like Done rows: a muted line with the kind and size (file count / +N −M, or file name), and a relative age on the right of the title
- [x] In split view, an open comment does not leave a large empty gap in the opposite column (the draft/saved comment look itself is obelus-kmox)
- [x] Markdown: cap the reading width, thin rule under h1/h2, tighter list spacing
- [x] The "Changes requested" amber has enough contrast on the sidebar background (darker shade or a tinted badge)
- [x] The "Select a session to read it" empty state is centred and muted
- [x] Before/after renders of every `ui-scenarios` scenario (producing-ui-evidence)

## Summary of Changes

Settled with the user: a review row shows its real size, so the size went into the protocol rather than being left out.

- protocol: `DiffStat { files, additions, deletions }` and `SessionSummary.diff_stat: Option<DiffStat>`, an optional field that needs no version bump. `DiffStat::of_snapshot` is the only place that decides which kinds get one. `DiffStat::of_patch` is a strict unified-diff counter: it gives `None` for anything the app's parser would refuse (a hunk before a file header, a bad or mis-counted hunk, stray added lines), and a test ties it to the app's parser on the shared fixtures.
- obelusd: the store counts the stat when a session is filed and again when it loads at startup. It is not persisted. An unreadable patch is logged and listed with no stat rather than dropping the session.
- app: base font size 16 to 14px; pending rows show the age beside the title and a muted `Kind · N files · +A −D` (or `Annotate · file.md`) line, refreshed every minute; markdown gets a 720px reading width, a rule under h1/h2, and tighter spacing between list items; the Changes requested amber is darkened in light mode; the no-session state is centred. A saved comment card's header wraps, so Edit/Remove stay inside the card in split view. The kind label is shared by the header and the sidebar (`ui/session_labels.rs`).
- Split-view gap: only reduced. gpui-component pins each comment to its own column, so the full fix is follow-up obelus-fiti. At the user's request, the unsaved card keeps Cancel/Save below the text box.
- Spec: summaries carry `diff_stat`, and the sidebar row contents are described.
