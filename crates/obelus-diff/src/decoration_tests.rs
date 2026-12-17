use std::{cell::RefCell, rc::Rc};

use gpui_kit::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, StatefulInteractiveElement as _, Styled as _, TestAppContext, VisualTestContext,
    Window, div, px,
};

use super::{
    Diff, DiffGutterMarker, DiffLinePosition, DiffSide, DiffSpanHighlight, DiffState,
    decoration::SpanHighlights, document::fixture,
};

fn position(side: DiffSide, line: usize) -> DiffLinePosition {
    DiffLinePosition::new("file.txt", side, line)
}

#[test]
fn span_highlights_group_by_line_in_supplied_order() {
    let highlights = SpanHighlights::new([
        DiffSpanHighlight::new(position(DiffSide::Modified, 2), 4..8)
            .with_background(gpui_kit::red()),
        DiffSpanHighlight::new(position(DiffSide::Modified, 2), 12..15),
        DiffSpanHighlight::new(position(DiffSide::Original, 2), 0..3),
    ]);
    let line = highlights
        .at(&position(DiffSide::Modified, 2))
        .expect("two spans on the line");
    assert_eq!(line.len(), 2);
    assert_eq!(line[0].span(), 4..8);
    assert_eq!(line[0].background(), Some(gpui_kit::red()));
    assert_eq!(line[1].span(), 12..15);
    assert_eq!(line[1].background(), None);
    assert_eq!(
        highlights
            .at(&position(DiffSide::Original, 2))
            .map(<[_]>::len),
        Some(1)
    );
    assert!(highlights.at(&position(DiffSide::Original, 3)).is_none());
}

struct Host {
    state: Entity<DiffState>,
    markers: Vec<DiffGutterMarker>,
    spans: Vec<DiffSpanHighlight>,
    clicked: Rc<RefCell<Vec<DiffLinePosition>>>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicked = self.clicked.clone();
        div().w(px(600.)).h(px(400.)).child(
            Diff::new(&self.state)
                .size_full()
                .gutter_markers(self.markers.clone())
                .span_highlights(self.spans.clone())
                .render_gutter_marker(move |marker, _, _| {
                    let clicked = clicked.clone();
                    let target = marker.position().clone();
                    let selector = format!("marker-{}", marker.id());
                    div()
                        .id(marker.id().clone())
                        .size_3()
                        .debug_selector(move || selector)
                        .on_click(move |_, _, _| clicked.borrow_mut().push(target.clone()))
                }),
        )
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| {
        _ = window.draw(cx);
    });
}

fn show_markers(
    markers: Vec<DiffGutterMarker>,
    cx: &mut TestAppContext,
) -> (
    Entity<DiffState>,
    Rc<RefCell<Vec<DiffLinePosition>>>,
    &mut VisualTestContext,
) {
    show_decorations(markers, Vec::new(), cx)
}

fn show_decorations(
    markers: Vec<DiffGutterMarker>,
    spans: Vec<DiffSpanHighlight>,
    cx: &mut TestAppContext,
) -> (
    Entity<DiffState>,
    Rc<RefCell<Vec<DiffLinePosition>>>,
    &mut VisualTestContext,
) {
    cx.update(crate::test_app::init);
    let state = cx.new(|cx| {
        DiffState::new(
            [fixture::modified(
                "file.txt",
                "one\ntwo\nthree\n",
                "one\nTWO\nthree\n",
            )],
            cx,
        )
    });
    let clicked = Rc::new(RefCell::new(Vec::new()));
    let (_, cx) = cx.add_window_view({
        let state = state.clone();
        let clicked = clicked.clone();
        move |_, _| Host {
            state,
            markers,
            spans,
            clicked,
        }
    });
    for _ in 0..3 {
        draw(cx);
    }
    (state, clicked, cx)
}

#[gpui_kit::test]
fn gutter_markers_activate_without_selecting_lines(cx: &mut TestAppContext) {
    let (state, clicked, cx) = show_markers(
        vec![
            DiffGutterMarker::new("first", position(DiffSide::Modified, 2))
                .with_label("Open comment"),
            DiffGutterMarker::new("second", position(DiffSide::Modified, 2)),
        ],
        cx,
    );

    assert!(cx.debug_bounds("marker-second").is_none());
    let marker = cx
        .debug_bounds("marker-first")
        .expect("the first marker on the line is shown");
    cx.simulate_click(marker.center(), Default::default());
    draw(cx);
    assert_eq!(*clicked.borrow(), [position(DiffSide::Modified, 2)]);
    assert!(cx.update(|_, cx| state.read(cx).selected_lines().is_none()));
}

#[gpui_kit::test]
fn a_marker_on_an_unchanged_lines_old_side_shows_in_unified_view(cx: &mut TestAppContext) {
    let (state, _, cx) = show_markers(
        vec![DiffGutterMarker::new(
            "old-side",
            position(DiffSide::Original, 1),
        )],
        cx,
    );
    assert_eq!(
        cx.update(|_, cx| state.read(cx).mode()),
        super::DiffMode::Unified
    );
    assert!(cx.debug_bounds("marker-old-side").is_some());
}

#[gpui_kit::test]
fn a_span_highlight_on_an_unchanged_lines_old_side_paints_in_unified_view(cx: &mut TestAppContext) {
    let highlight = gpui_kit::red();
    let (state, _, cx) = show_decorations(
        Vec::new(),
        vec![
            DiffSpanHighlight::new(position(DiffSide::Original, 1), 0..2)
                .with_background(highlight),
        ],
        cx,
    );
    let painted = cx.update(|_, cx| {
        let geometry = state.read(cx).geometry().borrow();
        let line = geometry
            .lines()
            .iter()
            .find(|line| line.id.side == DiffSide::Modified && line.id.ix == 0)
            .expect("the unchanged first line is shown");
        line.text.background_colors().collect::<Vec<_>>()
    });
    assert!(painted.contains(&highlight), "{painted:?}");
}

#[gpui_kit::test]
fn an_unchanged_lines_old_side_selection_paints_its_unified_row(cx: &mut TestAppContext) {
    let (state, _, cx) = show_markers(Vec::new(), cx);
    state.update(cx, |state, cx| {
        state.set_selected_lines(
            Some(super::DiffLineRange::new(
                "file.txt",
                DiffSide::Original,
                1,
                1,
            )),
            cx,
        )
    });
    for _ in 0..2 {
        draw(cx);
    }
    let (selection, painted) = cx.update(|_, cx| {
        let geometry = state.read(cx).geometry().borrow();
        let line = geometry
            .lines()
            .iter()
            .find(|line| line.id.side == DiffSide::Modified && line.id.ix == 0)
            .expect("the unchanged first line is shown");
        (
            gpui_kit::component::ActiveTheme::theme(cx).selection,
            line.text.background_colors().collect::<Vec<_>>(),
        )
    });
    assert!(painted.contains(&selection), "{painted:?}");
}
