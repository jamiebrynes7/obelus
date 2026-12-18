use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, ScrollDelta,
    ScrollEvent, Styled as _, TestAppContext, VisualTestContext, Window, div, point, px,
};

use super::{Diff, DiffEvent, DiffLinePosition, DiffSide, DiffState, document::fixture};

const LINES: usize = 300;

struct Host {
    state: Entity<DiffState>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(400.))
            .h(px(200.))
            .child(Diff::new(&self.state).size_full())
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| {
        _ = window.draw(cx);
    });
}

fn long_patch(cx: &mut TestAppContext) -> (Entity<DiffState>, &mut VisualTestContext) {
    cx.update(crate::test_app::init);
    let original = (0..LINES)
        .map(|ix| format!("old {ix}\n"))
        .collect::<String>();
    let modified = (0..LINES)
        .map(|ix| format!("new {ix}\n"))
        .collect::<String>();
    let state =
        cx.new(|cx| DiffState::new([fixture::modified("long.txt", &original, &modified)], cx));
    let (_, cx) = cx.add_window_view({
        let state = state.clone();
        move |_, _| Host { state }
    });
    for _ in 0..3 {
        draw(cx);
    }
    (state, cx)
}

#[gpui_kit::test]
fn the_whole_patch_keeps_its_height_after_the_first_layout(cx: &mut TestAppContext) {
    let (state, cx) = long_patch(cx);
    let (max, viewport) = cx.update(|_, cx| {
        let list = state.read(cx).list();
        (
            list.max_offset_for_scrollbar().y,
            list.viewport_bounds().size.height,
        )
    });
    assert!(
        max > viewport * 10.,
        "max offset {max:?} for a {viewport:?} viewport"
    );
}

#[gpui_kit::test]
fn the_wheel_scrolls_past_the_rows_rendered_so_far(cx: &mut TestAppContext) {
    let (state, cx) = long_patch(cx);
    for _ in 0..50 {
        cx.simulate_event(ScrollEvent {
            position: point(px(100.), px(120.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
            ..Default::default()
        });
        draw(cx);
    }
    let top = cx.update(|_, cx| state.read(cx).list().logical_scroll_top().item_ix);
    assert!(top > 40, "scrolled to row {top}");
}

#[gpui_kit::test]
fn a_revealed_line_lands_below_the_pinned_header(cx: &mut TestAppContext) {
    let (state, cx) = long_patch(cx);
    let position = DiffLinePosition::new("long.txt", DiffSide::Modified, 150);
    state.update(cx, |state, cx| state.scroll_to_line(position.clone(), cx));
    for _ in 0..3 {
        draw(cx);
    }
    let (gap, row_height) = cx.update(|_, cx| {
        let state = state.read(cx);
        let row = state.source_row(&position).expect("line has a row");
        let list = state.list();
        let bounds = list.bounds_for_item(row).expect("target row is rendered");
        (
            bounds.top() - list.viewport_bounds().top(),
            bounds.size.height,
        )
    });
    assert!(
        gap >= row_height,
        "line {gap:?} below the viewport top, rows {row_height:?} tall"
    );
}

#[gpui_kit::test]
fn the_top_visible_line_skips_the_rows_without_the_side(cx: &mut TestAppContext) {
    let (state, cx) = long_patch(cx);
    let line =
        |cx: &mut VisualTestContext, side| cx.update(|_, cx| state.read(cx).top_visible_line(side));
    assert_eq!(
        line(cx, DiffSide::Original),
        Some(DiffLinePosition::new("long.txt", DiffSide::Original, 1)),
    );
    assert_eq!(line(cx, DiffSide::Modified), None);

    let position = DiffLinePosition::new("long.txt", DiffSide::Modified, 150);
    state.update(cx, |state, cx| state.scroll_to_line(position, cx));
    for _ in 0..3 {
        draw(cx);
    }
    let modified = line(cx, DiffSide::Modified).expect("the revealed line is visible");
    assert!(
        (146..=150).contains(&modified.line()),
        "top modified line {}",
        modified.line()
    );
    assert_eq!(
        line(cx, DiffSide::Original),
        Some(DiffLinePosition::new("long.txt", DiffSide::Original, 300)),
    );
}

#[gpui_kit::test]
fn a_wheel_scroll_emits_scrolled(cx: &mut TestAppContext) {
    let (state, cx) = long_patch(cx);
    let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let record = events.clone();
    let _subscription = cx.update(|_, cx| {
        cx.subscribe(&state, move |_, event: &DiffEvent, _| {
            record.borrow_mut().push(event.clone());
        })
    });
    for _ in 0..50 {
        cx.simulate_event(ScrollEvent {
            position: point(px(100.), px(120.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
            ..Default::default()
        });
        draw(cx);
    }
    let scrolled = events
        .borrow()
        .iter()
        .filter(|event| matches!(event, DiffEvent::Scrolled))
        .count();
    assert_eq!(scrolled, 50, "one Scrolled event per wheel scroll");
    let top = cx.update(|_, cx| {
        state
            .read(cx)
            .top_visible_line(DiffSide::Original)
            .expect("a deletion row is visible")
    });
    assert!(top.line() > 40, "top original line {}", top.line());
}

#[gpui_kit::test]
fn a_mode_switch_at_the_top_keeps_the_file_header_in_view(cx: &mut TestAppContext) {
    cx.update(crate::test_app::init);
    let line = |prefix: &str, ix: usize| {
        format!(
            "{prefix} {ix} {}\n",
            "a line wider than its column ".repeat(3)
        )
    };
    let original = (0..40).map(|ix| line("old", ix)).collect::<String>();
    let modified = (0..40).map(|ix| line("new", ix)).collect::<String>();
    let state =
        cx.new(|cx| DiffState::new([fixture::modified("long.txt", &original, &modified)], cx));
    let (_, cx) = cx.add_window_view({
        let state = state.clone();
        move |_, _| Host { state }
    });
    for _ in 0..3 {
        draw(cx);
    }
    let top =
        |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).list().logical_scroll_top());
    assert_eq!(top(cx).item_ix, 0, "starts at the file header");

    state.update(cx, |state, cx| state.set_mode(super::DiffMode::Split, cx));
    for _ in 0..3 {
        draw(cx);
    }
    let after = top(cx);
    assert_eq!(
        (after.item_ix, after.offset_in_item),
        (0, px(0.)),
        "the file header stays in view"
    );
}

#[cfg(feature = "test-support")]
fn lefts(cx: &mut VisualTestContext, id: gpui_kit::ElementId) -> Vec<gpui_kit::Pixels> {
    cx.update(|window, _| {
        gpui_kit::base::test_support::find_all(window, &[], &id)
            .into_iter()
            .map(|element| element.bounds().left())
            .collect()
    })
}

#[cfg(feature = "test-support")]
#[gpui_kit::test]
fn split_columns_keep_half_the_viewport_beside_a_long_line(cx: &mut TestAppContext) {
    cx.update(crate::test_app::init);
    let original = format!("{}\nshared\n", "long ".repeat(200));
    let modified = "short\nshared\n";
    let state = cx.new(|cx| {
        let mut state = DiffState::new([fixture::modified("long.txt", &original, modified)], cx);
        state.set_mode(super::DiffMode::Split, cx);
        state
    });
    let (_, cx) = cx.add_window_view({
        let state = state.clone();
        move |_, _| Host { state }
    });
    for _ in 0..3 {
        draw(cx);
    }
    let gutters = || gpui_kit::ElementId::from(("line", 0usize));
    let sources = || gpui_kit::ElementId::from("source");
    let gutters_before = lefts(cx, gutters());
    let before = lefts(cx, sources());
    assert_eq!(gutters_before.len(), 2, "one gutter per side");
    assert_eq!(before.len(), 4, "two sides of two lines");
    assert!(
        before.iter().all(|left| *left < px(400.)),
        "both columns start inside the 400px viewport: {before:?}"
    );

    cx.simulate_event(ScrollEvent {
        position: point(px(100.), px(60.)),
        delta: ScrollDelta::Pixels(point(px(-200.), px(0.))),
        ..Default::default()
    });
    for _ in 0..2 {
        draw(cx);
    }
    let offset = cx.update(|_, cx| state.read(cx).horizontal_scroll().offset().x);
    assert!(offset < px(0.), "the long line scrolls: {offset:?}");
    assert_eq!(
        lefts(cx, gutters()),
        gutters_before,
        "the columns stay in place"
    );
    let after = lefts(cx, sources());
    assert!(
        after
            .iter()
            .zip(&before)
            .all(|(after, before)| after < before),
        "the code of both columns scrolls: {before:?} -> {after:?}"
    );
}

#[cfg(feature = "test-support")]
#[gpui_kit::test]
fn file_headers_stay_in_the_viewport_under_horizontal_scrolling(cx: &mut TestAppContext) {
    cx.update(crate::test_app::init);
    let original = format!("{}\nshared\n", "long ".repeat(200));
    let modified = "short\nshared\n";
    for mode in [super::DiffMode::Unified, super::DiffMode::Split] {
        let state = cx.new(|cx| {
            let mut state =
                DiffState::new([fixture::modified("long.txt", &original, modified)], cx);
            state.set_mode(mode, cx);
            state
        });
        let (_, cx) = cx.add_window_view({
            let state = state.clone();
            move |_, _| Host { state }
        });
        for _ in 0..3 {
            draw(cx);
        }
        let header = |cx: &mut VisualTestContext| {
            cx.update(|window, _| {
                gpui_kit::base::test_support::find(window, &[], &"file-header".into())
                    .expect("the file header is rendered")
                    .bounds()
            })
        };
        let before = header(cx);
        assert!(
            before.left() >= px(0.) && before.right() <= px(400.),
            "{mode:?}: the header fits the 400px viewport: {before:?}"
        );

        cx.simulate_event(ScrollEvent {
            position: point(px(100.), px(60.)),
            delta: ScrollDelta::Pixels(point(px(-200.), px(0.))),
            ..Default::default()
        });
        for _ in 0..2 {
            draw(cx);
        }
        let offset = cx.update(|_, cx| state.read(cx).horizontal_scroll().offset().x);
        assert!(
            offset < px(0.),
            "{mode:?}: the long line scrolls: {offset:?}"
        );
        assert_eq!(header(cx), before, "{mode:?}: the header stays in place");
    }
}

#[test]
fn pinned_file_follows_the_viewport_top() {
    use gpui_kit::ListOffset;

    use super::state::DisplayRow;
    let code = |file| DisplayRow::Code {
        file,
        original: Some(0),
        modified: Some(0),
        changed: false,
    };
    let rows = [
        DisplayRow::File(0),
        code(0),
        code(0),
        DisplayRow::File(1),
        code(1),
    ];
    let headers = [0, 3];
    let at = |item_ix, offset: f32| ListOffset {
        item_ix,
        offset_in_item: px(offset),
    };
    assert_eq!(super::pinned_file(&rows, &headers, at(0, 0.)), None);
    assert_eq!(super::pinned_file(&rows, &headers, at(0, 4.)), Some(0));
    assert_eq!(super::pinned_file(&rows, &headers, at(2, 0.)), Some(0));
    assert_eq!(super::pinned_file(&rows, &headers, at(3, 0.)), None);
    assert_eq!(super::pinned_file(&rows, &headers, at(3, 2.)), Some(1));
    assert_eq!(super::pinned_file(&rows, &headers, at(9, 0.)), None);
}

#[gpui_kit::test]
fn collapsing_the_scrolled_file_shows_its_header(cx: &mut TestAppContext) {
    cx.update(crate::test_app::init);
    let text = |tag: &str| {
        (0..LINES)
            .map(|ix| format!("{tag} {ix}\n"))
            .collect::<String>()
    };
    let state = cx.new(|cx| {
        DiffState::new(
            [
                fixture::modified("first.txt", &text("old"), &text("new")),
                fixture::modified("second.txt", &text("older"), &text("newer")),
            ],
            cx,
        )
    });
    let (_, cx) = cx.add_window_view({
        let state = state.clone();
        move |_, _| Host { state }
    });
    for _ in 0..3 {
        draw(cx);
    }
    let position = DiffLinePosition::new("first.txt", DiffSide::Modified, 150);
    state.update(cx, |state, cx| state.scroll_to_line(position, cx));
    draw(cx);
    state.update(cx, |state, cx| state.toggle_file_collapsed(0, cx));
    draw(cx);
    let (top, header) = cx.update(|_, cx| {
        let state = state.read(cx);
        (
            state.list().logical_scroll_top().item_ix,
            state.header_rows()[0],
        )
    });
    assert_eq!(top, header, "the collapsed file's header tops the viewport");
}

#[gpui_kit::test]
fn a_click_on_the_pinned_header_does_not_reach_the_line_beneath(cx: &mut TestAppContext) {
    let (state, cx) = long_patch(cx);
    let position = DiffLinePosition::new("long.txt", DiffSide::Modified, 150);
    state.update(cx, |state, cx| state.scroll_to_line(position, cx));
    for _ in 0..3 {
        draw(cx);
    }
    let top = cx.update(|_, cx| state.read(cx).list().viewport_bounds().top());
    cx.simulate_click(point(px(16.), top + px(4.)), Default::default());
    for _ in 0..3 {
        draw(cx);
    }
    assert_eq!(cx.update(|_, cx| state.read(cx).selected_lines()), None);
}

#[gpui_kit::test]
fn the_wheel_over_the_pinned_header_still_scrolls_the_diff(cx: &mut TestAppContext) {
    let (state, cx) = long_patch(cx);
    let position = DiffLinePosition::new("long.txt", DiffSide::Modified, 150);
    state.update(cx, |state, cx| state.scroll_to_line(position, cx));
    for _ in 0..3 {
        draw(cx);
    }
    let (top, before) = cx.update(|_, cx| {
        let list = state.read(cx).list();
        (
            list.viewport_bounds().top(),
            list.logical_scroll_top().item_ix,
        )
    });
    cx.simulate_event(ScrollEvent {
        position: point(px(100.), top + px(4.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(-200.))),
        ..Default::default()
    });
    for _ in 0..3 {
        draw(cx);
    }
    let after = cx.update(|_, cx| state.read(cx).list().logical_scroll_top().item_ix);
    assert!(after > before, "scrolled from row {before} to {after}");
}

#[cfg(feature = "test-support")]
#[gpui_kit::test]
fn a_pinned_header_holds_still_in_the_frame_of_a_sideways_swipe_past_either_edge(
    cx: &mut TestAppContext,
) {
    cx.update(crate::test_app::init);
    let wide = "wide ".repeat(40);
    let original = (0..LINES)
        .map(|ix| format!("old {ix} {wide}\n"))
        .collect::<String>();
    let modified = (0..LINES)
        .map(|ix| format!("new {ix} {wide}\n"))
        .collect::<String>();
    for mode in [super::DiffMode::Unified, super::DiffMode::Split] {
        let state = cx.new(|cx| {
            let mut state =
                DiffState::new([fixture::modified("long.txt", &original, &modified)], cx);
            state.set_mode(mode, cx);
            state
        });
        let (_, cx) = cx.add_window_view({
            let state = state.clone();
            move |_, _| Host { state }
        });
        for _ in 0..3 {
            draw(cx);
        }
        let swipe = |cx: &mut VisualTestContext, x: f32, y: f32| {
            cx.simulate_event(ScrollEvent {
                position: point(px(100.), px(120.)),
                delta: ScrollDelta::Pixels(point(px(x), px(y))),
                ..Default::default()
            });
            cx.run_until_parked();
        };
        let pinned_left = |cx: &mut VisualTestContext| {
            cx.update(|window, _| {
                let pinned = gpui_kit::ElementId::from(("diff-pinned-header", 0usize));
                gpui_kit::base::test_support::find_all(window, &[], &"file-header-toggle".into())
                    .into_iter()
                    .find(|header| header.path().contains(&pinned))
                    .map(|header| header.bounds().left())
            })
        };
        let offset = |cx: &mut VisualTestContext| {
            cx.update(|_, cx| {
                let state = state.read(cx);
                (
                    state.horizontal_offset(),
                    state.strip_width() - state.viewport().width,
                )
            })
        };

        swipe(cx, 0., -400.);
        for _ in 0..2 {
            draw(cx);
        }
        let resting = pinned_left(cx);
        assert!(resting.is_some(), "{mode:?}: the header is pinned");

        swipe(cx, -20000., 0.);
        assert_eq!(pinned_left(cx), resting, "{mode:?}: past the right edge");
        let (scrolled, range) = offset(cx);
        assert!(range > px(0.), "{mode:?}: the strip overflows: {range:?}");
        assert!(
            (scrolled - range).abs() < px(1.),
            "{mode:?}: scrolled to the right edge: {scrolled:?} of {range:?}"
        );

        swipe(cx, 20000., 0.);
        assert_eq!(pinned_left(cx), resting, "{mode:?}: past the left edge");
        assert_eq!(offset(cx).0, px(0.), "{mode:?}: scrolled to the left edge");
    }
}
