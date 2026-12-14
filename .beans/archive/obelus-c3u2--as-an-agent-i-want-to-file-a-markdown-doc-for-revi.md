---
# obelus-c3u2
title: As an agent, I want to file a markdown doc for review
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-29T12:18:04Z
parent: obelus-255b
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Architecture, Session model, Store, Protocol, CLI: `obelus`, Error handling

## What to build

`obelus annotate --title <text> <file>` snapshots the file into a new session held by `obelusd` and prints `{"id": …}`. This first story also establishes the repo: Cargo workspace, flake with devShell and checks (fmt, clippy, tests), shared protocol/session types, and the daemon's store, socket, `hello` version check and `create`/`get`/`list` requests.

## Acceptance criteria

- [x] `obelus annotate --title T doc.md` prints an id; the session directory holds the metadata and a copy of the content, and `list` returns it
- [x] A missing file or an empty/absent `--title` exits 1 with nothing filed
- [x] An unreachable daemon, or a protocol version mismatch, exits 2 with a message naming the socket path (or both versions)
- [x] Session writes are atomic (temp file + rename)
- [x] Verified by committed tests that `nix flake check` runs: CLI integration tests against a real `obelusd` on a temp `OBELUS_HOME`, covering each case above

## Decisions

- The workspace, flake and checks already landed in obelus-9jip; this story builds on them.
- Crates: `obelus-protocol` (session + protocol types), `obelusd` (lib + bin: store, server), `obelus` (CLI). CLI integration tests run the `obelusd` lib in-process on a temp `OBELUS_HOME` and spawn the `obelus` binary.
- `obelusd` uses tokio; the CLI stays blocking std.
- Dependencies: serde, serde_json, clap (derive), jiff, getrandom, tokio; tempfile for tests.
- Wire format: newline-delimited JSON, messages tagged by `type`; any request may be answered with `{"type":"error","message":...}`.

## Summary of Changes

- Split the workspace into `obelus-protocol` (session and wire types, `Home`), `obelusd` (lib + bin) and `obelus` (CLI lib + bin); dependencies live in `[workspace.dependencies]`.
- Protocol: newline-delimited JSON tagged by `type`. Handshake is `ClientHello`/`DaemonHello` with a typed `VersionMismatch` that names both versions; requests `create`/`get`/`list`. `SessionId` and `Title` validate on construction and deserialisation (ids cannot escape the sessions dir).
- Session model: `Filing` (title, group, kind-tagged `Subject`) is shared by `NewSession`, the persisted `SessionMetadata` (session.json) and the wire `SessionSummary`, so decision state can join the summary later without touching session.json.
- Store: each session directory is staged and renamed into place (the rename is the commit point); the snapshot's file name is chosen by kind; the store root is created 0700.
- Daemon: tokio, one task per connection, store work on the blocking pool; refuses to start beside a live daemon and replaces a stale socket.
- CLI: `obelus annotate --title <text> <file>` snapshots the file, resolves the group from the git toplevel (else cwd), prints `{"id": …}`; exits 1 on usage/file errors, 2 on daemon errors (unreachable names the socket; reply timeout 30s).
- Tests: protocol shapes and round trips, store and staged-directory units, daemon connection tests over the real socket, and CLI integration tests against an in-process obelusd on a temp OBELUS_HOME; `git` added to the flake's rust-test check.

Follow-ups: obelus-mki6, obelus-qsu4, obelus-oubk, obelus-qrus.
