# obelus-diff

The diff component obelus draws reviews with: a patch parser, document model, view state, selection
and drawing.

It began as a copy of the Diff component in [gpui-kit](https://github.com/longbridge/gpui-kit)
0.13.0 (`crates/component/src/diff`), copyright Longbridge, licensed under the Apache License 2.0
(see `LICENSE-APACHE`). **The files have been modified**: they are adapted to build outside gpui-kit,
their comments are removed, and they change on their own from there. Changes are not sent back
upstream. `docs/specs/2026-12-16-own-the-diff.md` says why.

## Scroll benchmark

```bash
direnv exec . cargo run -q --release -p obelus-diff --example scroll-bench
```

It scrolls a generated 176-file patch through the component on its own, without a window on screen,
and prints how long each frame takes to lay out and paint. GPU work is not included. Use it to
compare one version with another on the same machine: frames in the real app take longer. Pass a patch file after `--` to scroll that instead.
