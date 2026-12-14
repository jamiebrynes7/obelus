---
# obelus-t6xj
title: Derive the lightbox's read-only mode from the live decision
status: completed
type: task
priority: low
created_at: 2026-12-06T12:46:59Z
updated_at: 2026-12-06T17:11:29Z
parent: obelus-mf3m
---

Raised in the ontological review of obelus-qah8 (a pre-existing finding).

LightboxMode (which tools the toolbar offers) is captured once when the lightbox opens, from decidable_session. The regions and the editable flag follow the live OpenDecision on every render. They agree today only because the window moves away from a session as soon as it leaves pending (follow_open_session_out_of_pending). If that ever changes, a lightbox opened while drafting would keep the Region tool over a decided session.

- [x] the toolbar's tools and the region content come from one source
- [x] a test pins a session decided under an open lightbox

## Summary of Changes

Lightbox no longer stores a LightboxMode. LightboxMode::of(Option<&OpenDecision>) derives it on every render and event from the same live OpenDecision that supplies the region content. Commenting means an editable draft. The same mode also sets the region cards' editable flag, so the toolbar, cursor, press handling and card editability all follow one predicate. Lightbox keeps only the user's chosen tool (None until one is picked), and Lightbox::tool(mode) resolves it against the live mode, falling back to the mode's first tool.

Tests:
- a unit test drives one lightbox from Commenting to Reading and checks that Region gives way to Pan and a drag draws nothing;
- a window test leaves a lightbox open while its draft starts sending, and checks that the Region tool disappears and a drag draws no region. It fails against the old 'any draft is commenting' rule.

Behaviour change: while a decision is sending, the lightbox offers only Zoom and Pan.
