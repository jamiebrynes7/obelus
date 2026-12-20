---
# obelus-cfei
title: Reach obelus-protocol items by module path and move single-consumer helpers out
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:56Z
updated_at: 2026-12-20T10:20:13Z
parent: obelus-04d3
blocked_by:
    - obelus-s0e1
---

Audit §2 ("Misplaced modules") and §3, Part 3 step 3, protocol pass. Remove obelus-protocol's 12 re-export lines (`src/lib.rs:16-39`), and move the helpers that have only one consumer out of protocol in the same pass.

## Scope

- Make protocol's modules `pub` and point the roughly 155 `obelus_protocol::` references across the workspace at their defining modules (`obelus_protocol::decision::Ruling`, `::session::SessionId`, `::messages::Request` …). The edit is mechanical. It also makes `decision::InvalidAnchor` reachable.
- Move the single-consumer helpers:
  - The markdown helpers (`parsed_document`, `ImageDefinitions`, `is_remote_image_reference`) become their own protocol module, or move to the app, their only user. Note the naming clash with the app's `parsed(source)` (`content/markdown.rs:359`).
  - `group_name` moves to the app (`ui/sidebar.rs`). See obelus-ebnc for naming the two group renderings.
  - `local_image_references` moves to the CLI. obelus-5r9b proposes moving more URL reading *into* protocol once a second consumer appears. Reconcile the two: keep `is_remote_image_reference` where the app can reach it, and leave a note on obelus-5r9b.
- `Request::encoded_len()`, so the CLI's `attach_request_bytes` (`local_images.rs:144`) stops building a whole `Request::Attach` to measure it.
- **Order:** land this before the case/verdict protocol bump, so that rename lands against module paths.

## Acceptance criteria

- [ ] `obelus-protocol/src/lib.rs` has no `pub use`, and its entry is deleted from `no-reexport`'s `ignores:` list.
- [ ] Every workspace reference uses the defining module's path.
- [ ] `group_name` lives in obelus-app and `local_image_references` in the CLI; the markdown helpers have one clear home.
- [ ] obelus-5r9b carries a note on where local-reference reading ended up.
- [ ] Validation passes.


## Related beans

obelus-5r9b (local image reference reading), obelus-ebnc (group renderings).
