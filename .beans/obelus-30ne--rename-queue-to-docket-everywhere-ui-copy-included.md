---
# obelus-30ne
title: Rename queue to docket everywhere, UI copy included
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-20T10:20:13Z
parent: obelus-04d3
blocked_by:
    - obelus-s0e1
---

Rename "queue" to **docket** everywhere, UI copy included, as recorded in `docs/vocabulary.md` (obelus-s0e1). Audit §8 "Naming the queue". This settles obelus-tdvq.

## Scope

- **obelus-app:**
  - `queue/` → `docket/`
  - `SessionQueue` → `Docket`
  - `QueueWindow` → `DocketWindow`
  - `show_queue_window`, `QUEUE_WINDOW_CONTEXT` and related identifiers
  - Test names and scenario names
- **obelusd:** `Queue` → `Docket` (`src/queue.rs` → `src/docket.rs`).
- **Protocol and CLI:** about 3 hits each. obelus-diff: 1 hit.
- **User-facing copy:** the window title, menu items, notifications and any "review queue" text become "docket".
- **Docs and skills:** the 17 mentions in `docs/specs/2026-11-28-obelus.md` (as a dated note, since specs are point-in-time), `CLAUDE.md` ("A native macOS review queue …") and the agent skills.
- **Not renamed:** macOS's "main dispatch queue" and other platform terms.
- **Scale:** about 720 case-insensitive `queue` hits across 71 files. Mostly mechanical; do it as one rename commit.

## Acceptance criteria

- [ ] `rg -i '\bqueue'` across `crates/`, skills and `CLAUDE.md` finds only platform terms.
- [ ] The window title and menus say Docket.
- [ ] obelus-tdvq is completed by this change.
- [ ] Validation passes, and UI scenarios show the new copy.


## Related beans

Settles obelus-tdvq. obelus-be0l (obelus-core) and obelus-4r5u (protocol bump) build on this.
