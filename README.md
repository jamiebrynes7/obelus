# obelus

A native macOS review queue for coding agents. Agents file markdown docs and code diffs for
review with the `obelus` CLI; they wait in one persistent window (Rust, gpui) until you decide;
the agent collects your decision whenever it asks.

Design: [`docs/specs/2026-11-28-obelus.md`](docs/specs/2026-11-28-obelus.md). Work is tracked
with [beans](https://github.com/hmans/beans) in `.beans/`.
