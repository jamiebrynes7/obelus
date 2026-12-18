---
# obelus-j6rw
title: Mark a pending session read or unread from its sidebar row
status: completed
type: task
priority: normal
created_at: 2026-12-18T10:43:33Z
updated_at: 2026-12-18T11:25:32Z
parent: obelus-7tjm
---

**Spec:** `docs/specs/2026-12-18-unread-sessions.md` — Session model, Store, Protocol, GUI › Marker, GUI › Context menu

## What to build

A pending session is read or unread, and the reviewer can see and change that from the sidebar. Every pending row shows a small dot left of its title: accent when unread, muted when read. Right-clicking a pending row offers one item that toggles the state. The state is held by obelusd, so it survives restarting obelusd and the app, and every subscribed client sees a change. Sessions filed before this show as unread. Done rows are unchanged.

## Acceptance criteria

- [x] obelusd answers `mark {id, read: true}` on a pending session with `marked`, records `read_at` in its `session.json`, and still reports it after a daemon restart; `mark {id, read: false}` clears it
- [x] Marking a session with the state it already has keeps its original `read_at` and publishes no event; a change publishes a `marked` event carrying the session's summary
- [x] `mark` on a decided session is refused with `already_decided`, and on an unknown or staged one with `unknown_session`
- [x] A `session.json` without `read_at` loads as unread; summaries in `list`, `subscribe` and events carry `read_at`, omitted when absent
- [x] The protocol version is 6, and the wire-shape tests cover the `mark` request, its `marked` reply and event, and `read_at` on a summary
- [x] Every pending row has a leading dot, blue when unread and a faded grey when read; Done rows have none
- [x] VoiceOver reads an unread pending row as its title followed by "unread", and a read one as its title alone
- [x] Right-clicking a pending row offers Mark as Read when unread and Mark as Unread when read; the row updates from the `marked` event, and a refused `mark` is logged and otherwise ignored; Done rows have no menu
- [x] A UI evidence scenario renders a pending list with read and unread rows

## Constraints

- `session.json` stays at format version 1.
- The Pending header and Dock badge keep counting pending sessions.
- The word "reviewed" is not used for this state.

## Notes

gpui-kit 0.13 already provides a context menu (`ContextMenuExt`).

## Summary of Changes

- Protocol version 6: `read_at` on session summaries, a `mark {id, read}` request answered `marked`, and a `marked` event published once per actual change. `Response::Session` is boxed.
- obelusd stores `read_at` in `session.json` (format version 1), rewrites it with a new `replace_file_atomically`, and refuses decided sessions with `already_decided` and unknown or staged ones with `unknown_session`.
- obelus-app: a dot left of each pending row's title (system blue when unread, half-opacity muted when read; a new `blue` palette role), a ", unread" VoiceOver label suffix, and a right-click Mark as Read or Mark as Unread item. Done rows are unchanged.
- Tests across store, connection, wire shape, app queue, link and sidebar, plus the `queue-read-and-unread` and `pending-row-menu` UI scenarios. The spec on this branch is amended to name the `marked` event and the colours as built.
