---
# obelus-c3u2
title: As an agent, I want to file a markdown doc for review
status: todo
type: feature
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-28T16:51:57Z
parent: obelus-255b
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Architecture, Session model, Store, Protocol, CLI: `obelus`, Error handling

## What to build

`obelus annotate --title <text> <file>` snapshots the file into a new session held by `obelusd` and prints `{"id": …}`. This first story also establishes the repo: Cargo workspace, flake with devShell and checks (fmt, clippy, tests), shared protocol/session types, and the daemon's store, socket, `hello` version check and `create`/`get`/`list` requests.

## Acceptance criteria

- [ ] `obelus annotate --title T doc.md` prints an id; the session directory holds the metadata and a copy of the content, and `list` returns it
- [ ] A missing file or an empty/absent `--title` exits 1 with nothing filed
- [ ] An unreachable daemon, or a protocol version mismatch, exits 2 with a message naming the socket path (or both versions)
- [ ] Session writes are atomic (temp file + rename)
- [ ] Verified by committed tests that `nix flake check` runs: CLI integration tests against a real `obelusd` on a temp `OBELUS_HOME`, covering each case above
