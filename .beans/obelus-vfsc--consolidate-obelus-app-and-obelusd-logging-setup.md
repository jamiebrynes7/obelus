---
# obelus-vfsc
title: Consolidate obelus-app and obelusd logging setup
status: todo
type: task
priority: low
created_at: 2026-12-02T14:05:40Z
updated_at: 2026-12-20T10:20:33Z
parent: obelus-255b
---

Spawned by obelus-xeik. obelus-app and obelusd each carry their own copy of `log_filter`, `log_start`, `install_panic_hook`, `log_panic` and the panic-logging test (`crates/*/src/logging.rs`). The field names and messages are a shared log vocabulary with two definitions. Move them into one home, either `obelus-protocol` (which owns `Home::logs` but has no `tracing` dependency) or a small new crate.

- [ ] One definition of the shared logging setup, used by both binaries


## Update (2026-12-20)

This is related to obelus-3h9t (moving obelusd's logging into its library, epic obelus-04d3).
