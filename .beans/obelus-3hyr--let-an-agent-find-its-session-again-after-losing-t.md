---
# obelus-3hyr
title: Let an agent find its session again after losing the id
status: draft
type: feature
created_at: 2026-12-02T13:11:39Z
updated_at: 2026-12-02T13:11:39Z
parent: obelus-255b
---

An agent that loses a session id (context compaction, a restarted process) has no way back to its session: `obelus wait` needs the id, the CLI has no `list`, and a filed session does not record who filed it. The likely result is that the agent files the session again and the queue holds a duplicate.

draftmux solves the same problem by recording the agent session that opened each draft and reading back with `draftmux show --source <session file>` (most recent match, others listed on stderr), with `list --cwd` as a fallback; its skill says never to re-open to recover (draftmux `crates/draftmux/src/show.rs`, `skill.md`).

This changes the session model and the protocol, so it needs a decision before building.

- [ ] Decide what identifies the filer: an optional `origin` stored on the session, taken from `CLAUDE_CODE_SESSION_ID` or a `--origin` flag (first confirm that Claude Code exports it to Bash tool calls)
- [ ] Decide the recovery command: `obelus wait --origin <x> --latest`, `obelus list [--group DIR] [--json]`, or both
- [ ] Update the spec (Session model, Protocol, CLI) and implement
