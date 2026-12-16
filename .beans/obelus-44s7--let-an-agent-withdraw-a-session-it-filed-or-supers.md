---
# obelus-44s7
title: Let an agent withdraw a session it filed, or supersede it with a new filing
status: draft
type: feature
created_at: 2026-12-11T17:30:27Z
updated_at: 2026-12-11T17:30:27Z
parent: obelus-fww2
---

Daily-driving feedback: an agent filed a session wrong, then filed a corrected one. The first session stayed pending in the queue, and nothing in the CLI could take it back. The reviewer had to see both and dismiss the stale one by hand.

Right now only the reviewer decides a session (Session model: `decision` is "set once, never changed", and the app is the only place that sets it). The agent-facing CLI (`obelus review | annotate | wait`) can file a session and wait on it, but it cannot withdraw one.

Wanted: an agent can withdraw a pending session it filed, either on its own or as part of filing the replacement, so the queue shows only the current filing.

This changes the CLI contract, and probably the protocol and the decision vocabulary, so it needs a decision before building.

- [ ] Decide the CLI shape: a standalone `obelus dismiss <id>` (or `withdraw`), a `--supersedes <id>` flag on `review`/`annotate` that files the new session and withdraws the old one in one request, or both
- [ ] Decide how a withdrawn session is recorded: reuse `dismissed` with no annotations, or add a distinct outcome (e.g. `withdrawn`/`superseded`, pointing at the replacement) so that a `wait` on the old id and the Done view can tell "the agent took it back" apart from "the reviewer dismissed it"
- [ ] Decide what happens when the session is already decided (refuse with a clear error, and leave the decision alone), and what happens to the reviewer's draft annotations if they had the session open
- [ ] Update the spec (Session model, Protocol, CLI, GUI) and the requesting-user-review skill so it withdraws or supersedes instead of leaving a stale filing
- [ ] Implement, withdraw the session's notification (see obelus-m4nw), and test it end to end through the socket

Related: obelus-3hyr (find a session again after losing its id) and obelus-4eid (a duplicate created on retry). Both leave stale duplicates in the queue, and withdrawing a session is one way to clean them up.
