---
# obelus-0d70
title: As an agent, I want to file a review with a description that guides the reviewer
status: completed
type: feature
priority: normal
created_at: 2026-12-03T21:02:53Z
updated_at: 2026-12-03T22:10:29Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

A review session carries only a title and a diff. An agent should be able to attach a description: what changed and why, where to start, what to look at closely, like a PR description. The reviewer sees it while reviewing.

Sketch:
- CLI: `obelus review --title ... --description FILE|-` (or `--description-file`), as markdown;
- protocol and store: an optional description on a review's filing, stored with the session (crates/obelus-protocol/src/session.rs, obelusd's store);
- app: render it as markdown above the diff, or as a collapsible panel, and maybe as a first entry in the file tree; shown on done sessions too.

This changes the wire protocol, the stored session format and the CLI, so settle these with the user before building:
- the flag's shape and whether inline text is allowed alongside a file or stdin (stdin is already used by `--patch -`);
- adding an optional field on the wire: follow the compatibility rule obelus-8hxp sets out, and check an older store still loads;
- whether annotate sessions get it too, or it is review only;
- whether the reviewer can annotate the description itself;
- where it sits in the UI.

Update the spec once decided.

## Acceptance
- [x] `obelus review` accepts a markdown description
- [x] obelusd stores it with the session and returns it; older stored sessions without one still load
- [x] The app shows it with the diff, for pending and done sessions
- [x] The spec describes it
- [x] Tests across CLI, protocol, store and app, and a UI scenario

## Decisions (settled with the user, 2026-12-03)

- CLI: `obelus review --description-file FILE`: markdown read from a file only, with no inline text and no stdin.
- Review only; annotate sessions get no description.
- Stored as content beside the snapshot: an optional `description` on `NewSession` and `Session` on the wire, kept in `sessions/<id>/description.md`. It never rides in queue summaries, and session.json's format is unchanged. An older store has no file and loads with none. The wire field is optional (serde default), so PROTOCOL_VERSION does not bump.
- Read-only: the reviewer cannot annotate the description, and the decision format is unchanged.
- App: a collapsible rendered-markdown panel above the diff, expanded by default, shown on done sessions too. No file-tree entry.

## Summary of Changes

- protocol: an optional `description` on `NewSession` and `Session`, omitted when absent. There is no PROTOCOL_VERSION bump, and summaries never carry it.
- obelusd: the store writes `description.md` in the same atomic directory write as the snapshot. `get` returns it, and a missing file (any older session) or an unreadable one (logged) serves the review without a description. The handler rejects, with `malformed_request`, a description on an annotate create or a blank one. `Reply::Once` is boxed because the larger `Response` tripped `large_enum_variant`.
- cli: `obelus review --description-file FILE`. A missing, unreadable or blank file fails without filing. `annotate` has no such flag.
- app: a collapsible Description panel under the header, above the file tree and diff, on pending and done reviews. It is aligned to the header's grid, rendered as `text_sm` markdown with headings near body size, capped at 40% of the pane, and opens expanded on every open. `ShownContent` became `Annotate | Review { description, patch: ShownPatch }`. `LineAnchor::description` was renamed `location` so the word has one meaning in the UI, and the reading width is shared with markdown.rs.
- UI scenarios: review-description, review-description-collapsed, review-long-description, decided-review-session-with-description. Reviews without a description render pixel-identical to before. The user approved the acceptance pass after two rounds (alignment, then spacing and heading size).
- spec: the session model, store layout, protocol paragraph and request table, CLI, and the GUI's review description.
- Follow-up: obelus-4n0j (heading scale in annotate documents).

obelus-8hxp (the general rule for adding wire fields) is left open. This change states its own compatibility reasoning in the spec, in the same way as `diff_stat`.
