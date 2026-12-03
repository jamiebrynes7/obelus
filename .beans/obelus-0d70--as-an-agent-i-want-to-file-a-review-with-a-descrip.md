---
# obelus-0d70
title: As an agent, I want to file a review with a description that guides the reviewer
status: todo
type: feature
priority: normal
created_at: 2026-12-03T21:02:53Z
updated_at: 2026-12-03T21:02:53Z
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
- [ ] `obelus review` accepts a markdown description
- [ ] obelusd stores it with the session and returns it; older stored sessions without one still load
- [ ] The app shows it with the diff, for pending and done sessions
- [ ] The spec describes it
- [ ] Tests across CLI, protocol, store and app, and a UI scenario
