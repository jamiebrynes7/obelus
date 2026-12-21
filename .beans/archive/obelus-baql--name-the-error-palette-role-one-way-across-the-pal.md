---
# obelus-baql
title: Name the error palette role one way across the palette and gpui-kit slots
status: scrapped
type: task
priority: low
created_at: 2026-12-15T16:41:26Z
updated_at: 2026-12-15T16:47:05Z
parent: obelus-g0or
---

The palette calls the role `error` (`crates/obelus-app/src/theme/palette.rs`), while gpui-kit calls it `danger` (`theme/slots.rs` maps `r.error` onto `s.danger`, `ButtonVariant::Danger`), and the theme test bridges the two names. Decide whether the palette should adopt gpui-kit's word or keep its own, and say so in one place. Raised by the ontological review of obelus-tq68 as pre-existing.

## Reasons for Scrapping

The user decided the palette keeps its own name, `error`. gpui-kit's `danger` stays a slot name that the palette maps onto, so there is nothing to unify.
