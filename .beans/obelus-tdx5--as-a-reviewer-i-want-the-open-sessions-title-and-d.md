---
# obelus-tdx5
title: As a reviewer, I want the open session's title and decision actions in a header
status: todo
type: feature
priority: normal
created_at: 2026-12-02T13:09:36Z
updated_at: 2026-12-02T13:13:15Z
parent: obelus-255b
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (Layout). This changes the spec: the bottom bar goes away and the window gains a header, so update the Layout section ("no toolbars", "Bottom bar") in the same change.

Design reference: draftmux's content header (title in bold, muted location beside it, actions on the right). Compared on 2026-12-02 against the `ui-scenarios` renders.

## What to build

The content pane's top strip, which today only holds the Unified/Split toggle, becomes a header for the open session:

- Left: the session title (bold), its group as a muted path beside it, and its kind.
- Right, pending session: the Unified/Split toggle (review only), then **Dismiss**, **Request changes**, **Approve**. Approve is the primary action, in the accent colour.
- Right, decided session: the decision and when it was made in place of the buttons; read-only as today.
- The bottom bar is removed.

The overall comment stays available but is not always visible: a **Comment** button in the header reveals a comment field under the header and hides it again. The text survives hiding it, the button shows when a comment has been written, and the submitted decision carries it as today. A decided session still shows its recorded comment.

## Acceptance criteria

- [ ] The header shows title, group and kind for pending and decided sessions
- [ ] Approve / Request changes / Dismiss in the header submit the decision, with the same locking while sending as the bottom bar had
- [ ] The overall comment field is hidden until revealed; its text survives hiding and is submitted with the decision
- [ ] No bottom bar remains; the spec's Layout section describes the header
- [ ] gpui tests cover deciding from the header with and without an overall comment
- [ ] Before/after renders of the affected `ui-scenarios` (producing-ui-evidence)

## Related

obelus-vmg6 (diff review shows its file tree) also wants the title in the header, plus a back action. This bean builds the header; obelus-vmg6 adds the back action and file tree on top of it, so it is blocked by this one.
