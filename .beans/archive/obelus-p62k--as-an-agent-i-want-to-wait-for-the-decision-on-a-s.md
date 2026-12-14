---
# obelus-p62k
title: As an agent, I want to wait for the decision on a session I filed
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-12-01T11:54:49Z
parent: obelus-255b
blocked_by:
    - obelus-c3u2
    - obelus-asbj
    - obelus-60vm
    - obelus-dzty
    - obelus-lfky
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Protocol (`decision`, `decide`), CLI: `obelus`, Data flow

## What to build

`obelus wait <id>` blocks until the session is decided and prints the decision JSON. It is safe to re-run. `decide` records a decision exactly once.

`wait` polls: the daemon answers a `decision` request at once (the decision, or pending; no snapshot), and the CLI repeats it about once a second on a fresh connection until there is a decision or its wall-clock `--timeout` deadline passes. No request is held open, so every poll keeps the client's ordinary reply timeout, and a poll that gets no reply exits 2 like any other unanswered request. This replaces the held-open `wait` request; see obelus-vbed.

## Acceptance criteria

- [x] A blocked `obelus wait` is released by a `decide` and prints the decision JSON (spec shape, plus `id`)
- [x] `obelus wait` on an already-decided session returns immediately with the same JSON
- [x] `--timeout 0` asks once and reports pending without sleeping
- [x] `--timeout` elapsing first prints `{"id":…,"status":"pending"}` and exits 3
- [x] An unknown id exits 2; a second `decide` on a session is rejected and the first decision stands
- [x] Verified by committed tests that `nix flake check` runs: daemon integration tests where a test client plays the decider

## Summary of Changes

- obelus-protocol: the spec decision model (`Verdict`, `Side`, `LineRange`, `Annotation`, `Ruling`, `Decision`), `decide` and `decision` requests, `decided` and `pending` responses.
- obelusd: `decide` stamps `decided_at` from the daemon clock and writes `decision.json` (a versioned `DecisionRecord`, never a wire type) with a no-clobber atomic write (stage, then `hard_link`). A second `decide` is refused with `already_decided` and the first decision stands. `decision` answers from the in-memory index entry, which now carries the decision. The store and queue share one `StoreError`. `staged_directory` became `staging` and holds both atomic writers.
- obelus-client: `decide` and `decision`.
- obelus CLI: `obelus wait <id> [--timeout <duration>]` polls `decision` about once a second, opening a fresh connection for each poll. It prints the decision plus `id` (exit 0), or `{"id","status":"pending"}` (exit 3) once the wall-clock deadline passes. `--timeout` takes bare seconds or a jiff duration; `0` asks once.
- Tests: store unit tests, daemon integration tests over the socket in which a second connection decides, and CLI tests against a real obelusd.

Not in this bean: the `decided` subscriber event and the decision on `Session`/`SessionSummary` (needed by obelus-k8lt and obelus-4jez), and loading decisions at startup (obelus-pnq4). Follow-ups: obelus-lsb7 (a short per-poll reply timeout), obelus-7juh (let `Client::connect()` find the default socket itself).
