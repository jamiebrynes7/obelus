use std::{cell::RefCell, rc::Rc};

use gpui_kit::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, Modifiers, MouseButton,
    MouseDownEvent, MouseUpEvent, ParentElement as _, Pixels, Point, Render,
    StatefulInteractiveElement as _, Styled as _, Subscription, TestAppContext, VisualTestContext,
    Window, div, point, px,
};

use super::{
    Diff, DiffEvent, DiffGutterMarker, DiffLinePosition, DiffMode, DiffSide, DiffState, RowDrawing,
    document::fixture, selection::selected_source_range,
};

const ORIGINAL: &str = "fn first() {\n    alpha(beta);\n}\nlast line\n";
const MODIFIED: &str = "fn first() {\n    gamma(delta_one);\n}\nlast line\n";
const FIRST_NUMBER: Pixels = px(16.);

type Log = Rc<RefCell<Vec<String>>>;

struct Host {
    state: Entity<DiffState>,
    hovered: Option<DiffLinePosition>,
    log: Log,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let host = cx.entity();
        let marker_log = self.log.clone();
        div()
            .w(px(900.))
            .h(px(300.))
            .child(gpui_kit::base::TextSelectionLayer)
            .child(
                Diff::new(&self.state)
                    .size_full()
                    .gutter_markers(
                        self.hovered
                            .clone()
                            .map(|line| DiffGutterMarker::new("comment", line)),
                    )
                    .render_gutter_marker(move |_, _, _| {
                        let log = marker_log.clone();
                        div().id("comment").size_full().on_click(move |_, _, _| {
                            log.borrow_mut().push("comment pressed".into())
                        })
                    })
                    .on_line_hover(move |line, _, cx| {
                        let line = line.cloned();
                        host.update(cx, |host, cx| {
                            host.log.borrow_mut().push(format!("hovered {line:?}"));
                            host.hovered = line.or(host.hovered.take());
                            cx.notify();
                        })
                    }),
            )
    }
}

struct Shown<'a> {
    cx: &'a mut VisualTestContext,
    state: Entity<DiffState>,
    log: Log,
    _records_events: Subscription,
}

impl<'a> Shown<'a> {
    fn open(drawing: RowDrawing, mode: DiffMode, cx: &'a mut TestAppContext) -> Self {
        cx.update(crate::test_app::init);
        cx.update(|cx| drawing.apply(cx));
        let file = fixture::modified("code.rs", ORIGINAL, MODIFIED);
        let state = cx.new(|cx| DiffState::new([file], cx).with_mode(mode));
        let log = Log::default();
        let records_events = cx.update(|cx| {
            let log = log.clone();
            cx.subscribe(&state, move |_, event: &DiffEvent, _| {
                log.borrow_mut().push(format!("{event:?}"))
            })
        });
        let (_, cx) = cx.add_window_view({
            let (state, log) = (state.clone(), log.clone());
            move |_, _| Host {
                state,
                hovered: None,
                log,
            }
        });
        let mut shown = Self {
            cx,
            state,
            log,
            _records_events: records_events,
        };
        shown.draw();
        shown
    }

    fn with_comment_lane(&mut self) {
        let text = self.text_at(DiffSide::Modified, 1, 0);
        self.move_to(text, None);
    }

    fn draw(&mut self) {
        for _ in 0..3 {
            self.cx.run_until_parked();
            self.cx.update(|window, cx| {
                _ = window.draw(cx);
            });
        }
    }

    fn text_at(&mut self, side: DiffSide, line: usize, column: usize) -> Point<Pixels> {
        self.cx.update(|_, cx| {
            let geometry = self.state.read(cx).geometry().borrow();
            let run = geometry
                .runs
                .iter()
                .find(|run| run.side == side && run.line_ix + 1 == line)
                .expect("the line is shown");
            let columns = run.display_range.len() as f32;
            let width = run.bounds.size.width / columns;
            point(
                run.bounds.left() + width * (column as f32 + 0.5),
                run.bounds.center().y,
            )
        })
    }

    fn number_at(&mut self, side: DiffSide, line: usize) -> Point<Pixels> {
        point(FIRST_NUMBER, self.text_at(side, line, 0).y)
    }

    fn move_to(&mut self, at: Point<Pixels>, pressed: Option<MouseButton>) {
        self.cx
            .simulate_mouse_move(at, pressed, Modifiers::default());
        self.draw();
    }

    fn press(&mut self, at: Point<Pixels>, click_count: usize) {
        self.cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            click_count,
            ..Default::default()
        });
        self.draw();
    }

    fn release(&mut self, at: Point<Pixels>, click_count: usize) {
        self.cx.simulate_event(MouseUpEvent {
            button: MouseButton::Left,
            position: at,
            click_count,
            ..Default::default()
        });
        self.draw();
    }

    fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) {
        self.move_to(from, None);
        self.press(from, 1);
        self.move_to(to, Some(MouseButton::Left));
        self.release(to, 1);
    }

    fn selected_source(&mut self) -> Option<String> {
        self.cx.update(|_, cx| {
            let state = self.state.read(cx);
            let (file, side, range) = selected_source_range(state.selection(), cx)?;
            Some(state.files()[file].source(side)[range].to_owned())
        })
    }

    fn log(&self) -> Vec<String> {
        self.log.borrow().clone()
    }
}

fn both_drawings(
    mode: DiffMode,
    cx: &mut TestAppContext,
    mut gesture: impl FnMut(&mut Shown) -> Vec<String>,
) -> Vec<String> {
    let elements = gesture(&mut Shown::open(RowDrawing::Elements, mode, cx));
    let painted = gesture(&mut Shown::open(RowDrawing::Painted, mode, cx));
    assert_eq!(elements, painted, "both drawings react alike in {mode:?}");
    painted
}

#[gpui_kit::test]
fn code_sits_in_the_same_place(cx: &mut TestAppContext) {
    for mode in [DiffMode::Unified, DiffMode::Split] {
        let places = both_drawings(mode, cx, |shown| {
            shown.cx.update(|_, cx| {
                let geometry = shown.state.read(cx).geometry().borrow();
                geometry
                    .runs
                    .iter()
                    .map(|run| format!("{:?} {} {:?}", run.side, run.line_ix, run.bounds.origin))
                    .collect()
            })
        });
        assert!(places.len() >= 5);
    }
}

#[gpui_kit::test]
fn hovering_a_line_offers_a_comment_button_that_can_be_pressed(cx: &mut TestAppContext) {
    for mode in [DiffMode::Unified, DiffMode::Split] {
        let log = both_drawings(mode, cx, |shown| {
            let text = shown.text_at(DiffSide::Modified, 2, 3);
            shown.move_to(text, None);
            let button = shown.cx.update(|window, cx| {
                let code_left = shown
                    .state
                    .read(cx)
                    .geometry()
                    .borrow()
                    .runs
                    .iter()
                    .find(|run| run.side == DiffSide::Modified && run.line_ix == 1)
                    .expect("the line is shown")
                    .bounds
                    .left();
                point(code_left - window.rem_size(), text.y)
            });
            shown.move_to(button, None);
            shown.press(button, 1);
            shown.release(button, 1);
            shown.log()
        });
        assert_eq!(log.last().map(String::as_str), Some("comment pressed"));
        assert!(log[0].starts_with("hovered Some"), "{log:?}");
    }
}

#[gpui_kit::test]
fn dragging_over_line_numbers_selects_lines(cx: &mut TestAppContext) {
    for mode in [DiffMode::Unified, DiffMode::Split] {
        let log = both_drawings(mode, cx, |shown| {
            let first = shown.number_at(DiffSide::Modified, 1);
            let last = shown.number_at(DiffSide::Modified, 3);
            shown.drag(first, last);
            let selected = shown
                .state
                .read_with(shown.cx, |state, cx| state.selected_text(cx));
            let mut log = shown.log();
            log.retain(|entry| !entry.starts_with("hovered"));
            log.push(selected);
            log
        });
        let selected = log.last().expect("a selection was recorded");
        assert!(selected.starts_with("fn first() {\n"), "{log:?}");
        assert!(selected.ends_with("}\n"), "{log:?}");
    }
}

#[gpui_kit::test]
fn clicking_a_line_number_selects_that_line(cx: &mut TestAppContext) {
    let log = both_drawings(DiffMode::Unified, cx, |shown| {
        let number = shown.number_at(DiffSide::Modified, 4);
        shown.move_to(number, None);
        shown.press(number, 1);
        shown.release(number, 1);
        vec![
            shown
                .state
                .read_with(shown.cx, |state, cx| state.selected_text(cx)),
        ]
    });
    assert_eq!(log, ["last line\n"]);
}

#[gpui_kit::test]
fn dragging_over_code_selects_text(cx: &mut TestAppContext) {
    for mode in [DiffMode::Unified, DiffMode::Split] {
        let selected = both_drawings(mode, cx, |shown| {
            shown.with_comment_lane();
            let from = shown.text_at(DiffSide::Modified, 2, 4);
            let to = shown.text_at(DiffSide::Modified, 4, 4);
            shown.drag(from, to);
            shown.selected_source().into_iter().collect()
        });
        assert_eq!(selected.len(), 1, "some text is selected in {mode:?}");
        assert!(
            selected[0].starts_with("gamma(delta_one);\n}\nlast"),
            "{selected:?}"
        );
    }
}

#[gpui_kit::test]
fn double_and_triple_clicks_select_a_word_and_a_line(cx: &mut TestAppContext) {
    for (clicks, expected) in [(2, "delta_one"), (3, "    gamma(delta_one);")] {
        let selected = both_drawings(DiffMode::Unified, cx, |shown| {
            shown.with_comment_lane();
            let word = shown.text_at(DiffSide::Modified, 2, 13);
            shown.move_to(word, None);
            for click in 1..=clicks {
                shown.press(word, click);
                shown.release(word, click);
            }
            shown.selected_source().into_iter().collect()
        });
        assert_eq!(selected, [expected]);
    }
}

#[gpui_kit::test]
fn voiceover_reads_each_line_with_its_side_and_change(cx: &mut TestAppContext) {
    for drawing in [RowDrawing::Elements, RowDrawing::Painted] {
        let mut shown = Shown::open(drawing, DiffMode::Unified, cx);
        shown.cx.simulate_accessibility_activation();
        shown.state.update(shown.cx, |_, cx| cx.notify());
        shown.draw();
        let tree = shown
            .cx
            .update(|window, _| window.debug_a11y_tree_json())
            .expect("an accessibility tree was built");
        for spoken in [
            "    gamma(delta_one);",
            "Modified line 2, added",
            "    alpha(beta);",
            "Original line 2, removed",
            "Select Modified line 2",
            "Select Original line 2",
        ] {
            assert!(
                tree.contains(spoken),
                "{drawing:?} lacks {spoken:?}: {tree}"
            );
        }
    }
}
