Date: 2026-12-18
Supersedes: docs/specs/2026-11-28-obelus.md §Store (session files), §Protocol (requests and events), §GUI: Obelus.app (sidebar rows)

# Unread sessions

## Purpose

Daily driving showed a glance at the pending list cannot tell the sessions the reviewer has not
looked at from those they have looked at but not decided. Each pending session is now **read** or
**unread**, and the sidebar marks the unread ones.

"Read" is the word throughout, in the UI, on the wire and in the store. "Reviewed" stays the name
of a diff file's tickbox and means nothing here.

Out of scope: read state on decided sessions, an unread count anywhere (the **Pending** header and
the Dock badge keep counting pending sessions), and any CLI surface.

## Session model

A session gains an optional `read_at` timestamp: when it was last marked read. Absent means
unread. It is meaningful only while the session is pending: it can be set or cleared only then,
and a decision leaves it as it was.

## Store

`read_at` is an optional field of `session.json`, omitted when absent. `session.json` stops being
written once: marking a session read or unread rewrites it, atomically like every write (temp file
in the same directory, then rename), under the lock every mutation holds.

The field needs no format version bump. Format version 1 already ignores unknown fields, so a
`session.json` without `read_at` (every session filed before this) loads as unread, and an older
daemon reading one with it ignores it. A `read_at` that is not a valid timestamp makes the record
malformed, and its session is logged and skipped like any other unreadable record.

## Protocol

Version 5 → 6, for a new request and a new event (every enum on the wire is closed).

| Request | Purpose |
|---------|---------|
| `mark`  | `{id, read: bool}`: mark a pending session read (`read_at` becomes now) or unread (`read_at` is cleared). Answered `marked`. |

- Marking a session with the state it already has changes nothing: a read session keeps its
  original `read_at`, and no event is published. It is still answered `marked`.
- A decided session is refused with `already_decided`, an id the daemon does not know with
  `unknown_session` (a staged session included, as it is not yet published), and a failed write with `storage`, leaving the in-memory state unchanged.
  No new error codes.
- A session summary carries `read_at`, omitted when absent, in `list`, `subscribe` and every event
  that carries a summary.
- A change is published to subscribers as a `marked` event carrying the session's summary, under the
  same lock as the write, so each subscriber sees it exactly once: in its `subscribe` reply or as
  the event.

## GUI

### Becoming read

A pending session becomes read once it has been open for 2 seconds while the queue window is the
key window. The 2 seconds are one unbroken stretch. Opening another session or the window losing
key status before they pass cancels the timer; it counts again from 0 when the session is opened
again, or when the window becomes key again with the session still open and unmarked since it was
opened. A session that stops pending before they pass is never marked. However it was
opened counts: a sidebar click, a notification's `obelus://` URL, or the app opening the next
pending session after a decision.

The timer fires at most once per opening. Once the session is marked, by the timer or by the menu
below, it stops until the session is opened again. A session marked unread while open therefore
stays unread until it is next opened. An already read session starts no timer.

The app sends `mark` and updates the row from the `marked` event, not optimistically. A refusal,
in practice only `already_decided` from a decision made elsewhere moments before, is logged and
otherwise ignored. A daemon that cannot be reached is the window's usual unreachable state; the
mark is not retried, and the session stays unread until it is next opened for 2 seconds.

### Marker

Every pending row has a small dot left of its title, centred on the title line, with the line
under the title indented to match: on an unread row it is the macOS system blue that Mail uses for
its unread dot (a `blue` role in the app's palette, which gpui-kit's `base.blue` slot follows); on a
read one it is the muted foreground colour at half opacity, so it recedes. The dot is the only
visual cue, and it tells the two apart by colour alone. VoiceOver reads an unread row as its
title followed by "unread" (e.g. "Fix the socket timeout, unread"), and a read row as its title
alone, so the state is not carried by colour alone.

Done rows show no dot and are not indented.

### Context menu

A secondary click on a pending row opens a menu with one item that toggles the state: **Mark as
Read** on an unread row, **Mark as Unread** on a read one. It sends `mark` like the timer does,
with the same handling of a refusal. Done rows have no menu.

## Data flow

Window key, session open → 2s timer → `mark {read: true}` → obelusd rewrites `session.json`,
publishes `marked` → every subscriber updates its summary → the sidebar mutes the row's dot. Mark as
Unread runs the same path with `read: false`.

## Testing seams

- obelusd store and protocol tests: `mark` sets and clears `read_at`, survives a daemon restart,
  is a no-op with no event when unchanged, refuses decided and unknown sessions, and a pre-existing
  `session.json` without the field loads as unread. The protocol crate's wire-shape tests cover
  the `mark` request, its `marked` reply and event, and `read_at` on a summary.
- obelus-app tests: the timer marks only after 2 seconds of the session open in a key window,
  starts over when either breaks, fires once per opening, and is not started for a read
  session; the context menu offers the toggling item on pending rows only; the row's accessible
  label includes "unread" when it is unread.
- UI evidence: a scenario rendering a pending list with read and unread rows, captured with the
  `producing-ui-evidence` skill.
