---
# obelus-tdvq
title: Settle what "queue" means across obelusd, obelus-app and the spec
status: todo
type: task
priority: low
created_at: 2026-11-30T15:11:02Z
updated_at: 2026-12-20T10:20:32Z
parent: obelus-255b
---

Spawned by obelus-69nb's ontological review.

"Queue" now carries several meanings: obelusd's `Queue` and the app's `SessionQueue` hold every session (pending and decided); the spec's "pending queue" means pending only; `QueueWindow` / `show_queue_window` is the whole main window, including the content pane and the future Done section.

Recommended: let "queue" mean all sessions (as the daemon and `SessionQueue` do), with "pending" a derived view; rename the queue window to e.g. `MainWindow`, and align the spec wording.

- [ ] Decide the meaning of "queue" and record it in the spec
- [ ] Rename app identifiers that disagree with it


## Settled (2026-12-20)

The user chose **docket**. "Queue" becomes docket everywhere, UI copy included: `Docket`, `DocketWindow`, obelusd `Docket`, the window title and menus. The word is recorded in `docs/vocabulary.md` by obelus-s0e1, and the rename is obelus-30ne under epic obelus-04d3. Close this when obelus-30ne lands.
