---
# obelus-m69u
title: Keep the pinned file header steady while scrolling a diff horizontally
status: completed
type: bug
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-18T10:06:15Z
parent: obelus-255b
blocked_by:
    - obelus-1425
---

From the e2e pass. In diff mode, scrolling horizontally quickly makes the top (pinned) file header move around erratically. It only happens when the vertical scroll is not at the very top.

## Cause (investigated 2026-12-05)

The bug is in gpui-kit, not obelus; the upstream fix is tracked by obelus-x9va. The pinned header cancels the horizontal scroll with the raw scroll offset, which `ScrollableMask` leaves unclamped until the strip's prepaint. A fast sideways swipe past either edge therefore paints the pinned bar shifted by the overshoot. obelus cannot work around it cleanly: the diff's horizontal scroll handle is `pub(crate)`.

## Reproduction

This test in crates/obelus-app/tests/review_diff.rs fails on gpui-kit 0.12.0 (after a 2000px swipe the pinned header painted at -1475.5px instead of 524.5px). It needs `ScrollDelta`, `Pixels`, `point` and `px` from `gpui_kit`. Assert on the frame painted by the scroll itself: one more `render_frame` re-renders from the clamped offset and hides the bug.

```rust
fn long_file() -> String {
    let added_lines: String = (1..=80)
        .map(|line| format!("+line {line} {}\n", "wide ".repeat(40)))
        .collect();
    format!(
        "diff --git a/src/long.rs b/src/long.rs\nnew file mode 100644\n--- /dev/null\n+++ b/src/long.rs\n@@ -0,0 +1,80 @@\n{added_lines}"
    )
}

fn pinned_header_left(window: &Window) -> Option<Pixels> {
    let headers = window.find_all_by_label("Collapse src/long.rs");
    let [header] = headers.as_slice() else {
        return None;
    };
    let pinned = !header
        .path()
        .contains(&ElementId::from(("diff-file", 0usize)));
    pinned.then(|| header.bounds().left())
}

fn swipe(cx: &mut TestAppContext, window: AnyWindowHandle, x: f32, y: f32) {
    cx.update_window(window, |_, window, cx| {
        window.scroll("diff-body", ScrollDelta::Pixels(point(px(x), px(y))), cx);
    })
    .unwrap();
    cx.run_until_parked();
}

#[gpui_kit::test]
fn a_pinned_file_header_holds_still_through_a_sideways_swipe_past_either_edge(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let window = open(cx, &daemon, "Long", &long_file());
    wait_until(cx, window, "the long file is rendered", |window, _| {
        window.try_find_by_label("Collapse src/long.rs").is_some()
    });

    swipe(cx, window, 0., -400.);
    let mut resting = None;
    wait_until(cx, window, "the long file's header is pinned", |window, _| {
        resting = pinned_header_left(window);
        resting.is_some()
    });

    for sideways in [2000., -20000., 20000.] {
        swipe(cx, window, sideways, 0.);
        cx.update_window(window, |_, window, _| {
            assert_eq!(
                pinned_header_left(window),
                resting,
                "the pinned header moved after a {sideways}px sideways swipe"
            );
        })
        .unwrap();
    }
}
```

## Todo

- [x] Clamp the pinned header's horizontal offset in obelus-diff (replaces the gpui-kit bump)
- [x] Land the reproduction test above, passing

## Now done in obelus-diff

obelus is taking its own copy of the Diff component (docs/specs/2026-12-16-own-the-diff.md), so this change is made there, not upstream. This replaces any step here about waiting for, bumping or raising it in gpui-kit.

Notes moved from obelus-x9va:

In gpui-component 0.12.0 (and on longbridge/gpui-kit main as of 2026-12-05), `HeaderPlacement::resolve` in crates/component/src/diff/mod.rs cancels the horizontal strip's offset with the raw `-state.horizontal_scroll().offset().x`. `ScrollableMask` (gpui-base scrollable_mask.rs) adds each wheel delta to that offset unclamped and leaves clamping to the strip's prepaint. The pinned header is built in DiffState's render, before that prepaint, so a fast sideways swipe past either edge paints the pinned bar shifted by the overshoot. Nothing re-renders afterwards, so it stays shifted until the next event. Header rows inside the list lay out after the clamp, which is why the bug only shows once a header is pinned (vertical scroll not at the top).

Fix: clamp `pin` to the strip's scrollable range [0, content width - viewport], as `split_offset` already does a few lines above. Add an upstream test: pin a header, swipe sideways by more than the overflow, and assert that the pinned bar's left edge does not move in the frame painted right after the event.

## Summary of Changes

The pinned file header now holds still through a fast sideways swipe past either edge. It cancelled horizontal scroll with the raw ScrollHandle offset, which ScrollableMask leaves unclamped until the strip's prepaint. The fix was made in obelus-diff, not gpui-kit.

- DiffState::strip_width() and DiffState::horizontal_offset() give the clamped offset (clamped to [0, strip_width - viewport]) one home. The raw handle is left to the scroll key handlers.
- CodePresentation.split_offset is replaced by horizontal_offset, which split rows read through PaintedRow::split_offset().
- HeaderPlacement's pin and CardPlacement merge into ViewportPin + pinned_to_viewport.
- Tests: the bean's reproduction test in obelus-app's review_diff.rs, plus a crate test in scroll_tests.rs over both diff modes that asserts on the frame painted by the swipe and fails without the clamp.
