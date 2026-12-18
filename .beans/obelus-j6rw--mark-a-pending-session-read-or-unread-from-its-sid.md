---
# obelus-j6rw
title: Mark a pending session read or unread from its sidebar row
status: todo
type: task
priority: normal
created_at: 2026-12-18T10:43:33Z
updated_at: 2026-12-18T10:43:43Z
parent: obelus-7tjm
---

**Spec:** `docs/specs/2026-12-18-unread-sessions.md` — Session model, Store, Protocol, GUI › Marker, GUI › Context menu

## What to build

A pending session is read or unread, and the reviewer can see and change that from the sidebar. Every pending row shows a small dot left of its title: accent when unread, muted when read. Right-clicking a pending row offers one item that toggles the state. The state is held by obelusd, so it survives restarting obelusd and the app, and every subscribed client sees a change. Sessions filed before this show as unread. Done rows are unchanged.

## Acceptance criteria

- [ ] obelusd answers `mark {id, read: true}` on a pending session with `marked`, records `read_at` in its `session.json`, and still reports it after a daemon restart; `mark {id, read: false}` clears it
- [ ] Marking a session with the state it already has keeps its original `read_at` and publishes no event; a change publishes a `read` event carrying the session's summary
- [ ] `mark` on a decided session is refused with `already_decided`, and on an unknown or staged one with `unknown_session`
- [ ] A `session.json` without `read_at` loads as unread; summaries in `list`, `subscribe` and events carry `read_at`, omitted when absent
- [ ] The protocol version is 6, and the wire-shape tests cover `mark`, `marked`, the `read` event and `read_at` on a summary
- [ ] Every pending row has a leading dot, accent when unread and muted when read; Done rows have none
- [ ] VoiceOver reads an unread pending row as its title followed by "unread", and a read one as its title alone
- [ ] Right-clicking a pending row offers Mark as Read when unread and Mark as Unread when read; the row updates from the `read` event, and a refused `mark` is logged and otherwise ignored; Done rows have no menu
- [ ] A UI evidence scenario renders a pending list with read and unread rows

## Constraints

- `session.json` stays at format version 1.
- The Pending header and Dock badge keep counting pending sessions.
- The word "reviewed" is not used for this state.

## Notes

gpui-kit 0.13 already provides a context menu (`ContextMenuExt`).
