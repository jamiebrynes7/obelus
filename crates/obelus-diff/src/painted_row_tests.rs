use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, Modifiers, MouseButton,
    MouseDownEvent, MouseUpEvent, ParentElement as _, Pixels, Point, Render, ScrollDelta,
    ScrollEvent, StatefulInteractiveElement as _, Styled as _, Subscription, TestAppContext,
    VisualTestContext, Window, div, point, px,
};

use super::{
    Diff, DiffAnnotation, DiffEvent, DiffFile, DiffGutterMarker, DiffLinePosition, DiffMode,
    DiffSide, DiffState, assembled_text::AssembledText, document::fixture,
    text_selection::SourceSelection,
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
                        div()
                            .id("comment")
                            .role(gpui_kit::Role::Button)
                            .aria_label("Comment here")
                            .size_full()
                            .on_click(move |_, _, _| {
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
    fn open(mode: DiffMode, cx: &'a mut TestAppContext) -> Self {
        cx.update(crate::test_app::init);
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
                .lines()
                .iter()
                .find(|run| run.id.side == side && run.id.ix + 1 == line)
                .expect("the line is shown");
            let columns = run.source_line().display().len() as f32;
            let width = run.text_bounds.size.width / columns;
            point(
                run.text_bounds.left() + width * (column as f32 + 0.5),
                run.text_bounds.center().y,
            )
        })
    }

    fn assembled(&mut self, side: DiffSide, line: usize) -> Rc<AssembledText> {
        self.cx.update(|_, cx| {
            let geometry = self.state.read(cx).geometry().borrow();
            geometry
                .lines()
                .iter()
                .find(|run| run.id.side == side && run.id.ix + 1 == line)
                .expect("the line is shown")
                .text
                .clone()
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

    fn text_selection_source(&mut self) -> Option<String> {
        self.cx.update(|_, cx| {
            let state = self.state.read(cx);
            let selection = SourceSelection::of(state.text_selection(), cx)?;
            Some(state.files()[selection.file].source(selection.side)[selection.range].to_owned())
        })
    }

    fn log(&self) -> Vec<String> {
        self.log.borrow().clone()
    }
}

fn on_screen(
    mode: DiffMode,
    cx: &mut TestAppContext,
    gesture: impl FnOnce(&mut Shown) -> Vec<String>,
) -> Vec<String> {
    gesture(&mut Shown::open(mode, cx))
}

#[gpui_kit::test]
fn hovering_a_line_offers_a_comment_button_that_can_be_pressed(cx: &mut TestAppContext) {
    for mode in [DiffMode::Unified, DiffMode::Split] {
        let log = on_screen(mode, cx, |shown| {
            let text = shown.text_at(DiffSide::Modified, 2, 3);
            shown.move_to(text, None);
            let button = shown.cx.update(|window, cx| {
                let code_left = shown
                    .state
                    .read(cx)
                    .geometry()
                    .borrow()
                    .lines()
                    .iter()
                    .find(|run| run.id.side == DiffSide::Modified && run.id.ix == 1)
                    .expect("the line is shown")
                    .text_bounds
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
        let log = on_screen(mode, cx, |shown| {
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
    let log = on_screen(DiffMode::Unified, cx, |shown| {
        let number = shown.number_at(DiffSide::Modified, 4);
        shown.move_to(number, None);
        shown.press(number, 1);
        shown.release(number, 1);
        let (text, side) = shown.state.read_with(shown.cx, |state, cx| {
            (
                state.selected_text(cx),
                state.line_selection().map(|lines| lines.side()),
            )
        });
        vec![text, format!("{side:?}")]
    });
    assert_eq!(log, ["last line\n", "Some(Modified)"]);
}

#[gpui_kit::test]
fn dragging_over_code_selects_text(cx: &mut TestAppContext) {
    for mode in [DiffMode::Unified, DiffMode::Split] {
        let selected = on_screen(mode, cx, |shown| {
            shown.with_comment_lane();
            let from = shown.text_at(DiffSide::Modified, 2, 4);
            let to = shown.text_at(DiffSide::Modified, 4, 4);
            shown.drag(from, to);
            shown.text_selection_source().into_iter().collect()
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
        let selected = on_screen(DiffMode::Unified, cx, |shown| {
            shown.with_comment_lane();
            let word = shown.text_at(DiffSide::Modified, 2, 13);
            shown.move_to(word, None);
            for click in 1..=clicks {
                shown.press(word, click);
                shown.release(word, click);
            }
            shown.text_selection_source().into_iter().collect()
        });
        assert_eq!(selected, [expected]);
    }
}

#[gpui_kit::test]
fn a_line_is_assembled_again_only_when_its_look_changes(cx: &mut TestAppContext) {
    let mut shown = Shown::open(DiffMode::Unified, cx);
    let first = shown.assembled(DiffSide::Modified, 4);
    shown.draw();
    let unchanged = shown.assembled(DiffSide::Modified, 4);
    assert!(Rc::ptr_eq(&first, &unchanged));

    let number = shown.number_at(DiffSide::Modified, 4);
    shown.press(number, 1);
    shown.release(number, 1);
    let lines_selected = shown.assembled(DiffSide::Modified, 4);
    assert!(
        Rc::ptr_eq(&first, &lines_selected),
        "selecting a line keeps its text"
    );

    let word = shown.text_at(DiffSide::Modified, 4, 1);
    shown.move_to(word, None);
    for click in 1..=2 {
        shown.press(word, click);
        shown.release(word, click);
    }
    let selected = shown.assembled(DiffSide::Modified, 4);
    assert!(!Rc::ptr_eq(&first, &selected));
}

fn open_file(
    file: DiffFile,
    mode: DiffMode,
    cx: &mut TestAppContext,
) -> (Entity<DiffState>, &mut VisualTestContext) {
    cx.update(crate::test_app::init);
    let state = cx.new(|cx| DiffState::new([file], cx).with_mode(mode));
    let (_, cx) = cx.add_window_view({
        let state = state.clone();
        move |_, _| Host {
            state,
            hovered: None,
            log: Log::default(),
        }
    });
    for _ in 0..3 {
        redraw(&state, cx);
    }
    (state, cx)
}

fn redraw(state: &Entity<DiffState>, cx: &mut VisualTestContext) {
    cx.run_until_parked();
    state.update(cx, |_, cx| cx.notify());
    cx.update(|window, cx| {
        _ = window.draw(cx);
    });
}

#[gpui_kit::test]
fn a_quick_drag_after_a_triple_click_still_ends_on_a_whole_line(cx: &mut TestAppContext) {
    let mut shown = Shown::open(DiffMode::Unified, cx);
    shown.with_comment_lane();
    let from = shown.text_at(DiffSide::Modified, 2, 13);
    let to = shown.text_at(DiffSide::Modified, 4, 2);
    shown.move_to(from, None);
    for click in 1..=3 {
        shown.press(from, click);
        if click < 3 {
            shown.release(from, click);
        }
    }
    shown
        .cx
        .simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    shown.release(to, 3);
    assert_eq!(
        shown.text_selection_source().as_deref(),
        Some("    gamma(delta_one);\n}\nlast line")
    );
}

#[gpui_kit::test]
fn shift_clicking_a_line_number_extends_the_line_selection(cx: &mut TestAppContext) {
    let mut shown = Shown::open(DiffMode::Split, cx);
    let first = shown.number_at(DiffSide::Original, 1);
    let last = shown.number_at(DiffSide::Original, 3);
    shown.press(first, 1);
    shown.release(first, 1);
    shown.cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: last,
        modifiers: Modifiers::shift(),
        click_count: 1,
        ..Default::default()
    });
    shown.release(last, 1);
    let selected = shown
        .state
        .read_with(shown.cx, |state, cx| state.selected_text(cx));
    assert_eq!(selected, "fn first() {\n    alpha(beta);\n}\n");
}

#[gpui_kit::test]
fn a_point_on_tabs_or_multibyte_text_finds_its_character(cx: &mut TestAppContext) {
    let text = "\té界x\n";
    let file = fixture::modified("text.txt", "old\n", text);
    let (state, cx) = open_file(file, DiffMode::Unified, cx);
    cx.update(|_, cx| {
        let geometry = state.read(cx).geometry().borrow();
        let line = geometry
            .lines()
            .iter()
            .find(|line| line.id.side == DiffSide::Modified)
            .expect("the new line is shown");
        let y = line.text_bounds.center().y;
        let at = |x| line.nearest_index(point(x, y));
        assert_eq!(at(line.text_bounds.left() - px(5.)), 0);
        assert_eq!(
            at(line.text_bounds.right() + px(5.)),
            line.source_line().display().len()
        );
        let display = line.source_line().display();
        for step in 0..60 {
            let x = line.text_bounds.left() + line.text_bounds.size.width * (step as f32 / 60.);
            assert!(display.is_char_boundary(at(x)));
        }
    });
}

#[gpui_kit::test]
fn code_scrolled_sideways_in_split_view_stays_in_its_column(cx: &mut TestAppContext) {
    let long = format!("{}\n", "long ".repeat(200));
    let file = fixture::modified("long.txt", &long, "short\n");
    let (state, cx) = open_file(file, DiffMode::Split, cx);
    cx.simulate_event(ScrollEvent {
        position: point(px(100.), px(60.)),
        delta: ScrollDelta::Pixels(point(px(-200.), px(0.))),
        ..Default::default()
    });
    for _ in 0..2 {
        redraw(&state, cx);
    }
    cx.update(|_, cx| {
        let geometry = state.read(cx).geometry().borrow();
        let [old, new] = geometry.lines() else {
            panic!("one line on each side");
        };
        assert!(old.text_bounds.left() < old.visible_text.left());
        assert!(old.visible_text.right() < px(450.));
        assert!(new.visible_text.left() > px(450.));
        let y = old.visible_text.center().y;
        let hovered = |x| {
            geometry
                .lines()
                .iter()
                .find_map(|line| line.hover_at(point(x, y)))
                .and_then(|hover| hover.line)
                .map(|line| line.side)
        };
        assert_eq!(hovered(px(440.)), Some(DiffSide::Original));
        assert_eq!(hovered(px(470.)), Some(DiffSide::Modified));
    });
}

#[gpui_kit::test]
fn a_press_on_a_very_long_line_lays_out_only_short_visible_runs(cx: &mut TestAppContext) {
    let long = "call(value_one, value_two);".repeat(2000);
    let file = fixture::modified("long.js", "old\n", &format!("{long}\n"));
    let (state, cx) = open_file(file, DiffMode::Unified, cx);
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: point(px(300.), px(90.)),
        click_count: 1,
        ..Default::default()
    });
    redraw(&state, cx);
    cx.update(|_, cx| {
        let geometry = state.read(cx).geometry().borrow();
        let lengths: Vec<_> = geometry
            .text_selection_runs()
            .iter()
            .map(|run| run.text().len())
            .collect();
        assert!(!lengths.is_empty());
        assert!(lengths.iter().all(|length| *length <= 512), "{lengths:?}");
        assert!(lengths.len() < 10, "only what is in view: {lengths:?}");
    });
}

#[gpui_kit::test]
fn a_press_beside_the_diff_lays_nothing_out_for_text_selection(cx: &mut TestAppContext) {
    let file = fixture::modified("code.rs", ORIGINAL, MODIFIED);
    let (state, cx) = open_file(file, DiffMode::Unified, cx);
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: point(px(1200.), px(90.)),
        click_count: 1,
        ..Default::default()
    });
    redraw(&state, cx);
    cx.update(|_, cx| {
        assert!(
            state
                .read(cx)
                .geometry()
                .borrow()
                .text_selection_runs()
                .is_empty()
        )
    });
}

struct Revealing {
    state: Entity<DiffState>,
    reveals: Rc<Cell<bool>>,
}

impl Render for Revealing {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let reveals = self.reveals.clone();
        div().w(px(600.)).h(px(200.)).child(
            Diff::new(&self.state)
                .size_full()
                .annotations([DiffAnnotation::line(
                    "comment",
                    DiffLinePosition::new("long.txt", DiffSide::Modified, 6),
                )])
                .render_annotation(move |_, _, _| {
                    let reveals = reveals.clone();
                    gpui_kit::canvas(
                        move |bounds, window, _| {
                            if reveals.get() {
                                window.request_autoscroll(bounds);
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .h(px(100.))
                    .w_full()
                }),
        )
    }
}

#[gpui_kit::test]
fn a_comment_scrolled_into_view_leaves_no_line_where_it_was(cx: &mut TestAppContext) {
    cx.update(crate::test_app::init);
    let text = (1..=60)
        .map(|line| format!("line {line}\n"))
        .collect::<String>();
    let state = cx.new(|cx| DiffState::new([DiffFile::unchanged("long.txt", &text)], cx));
    let reveals = Rc::new(Cell::new(false));
    let (_, cx) = cx.add_window_view({
        let (state, reveals) = (state.clone(), reveals.clone());
        move |_, _| Revealing { state, reveals }
    });
    for _ in 0..3 {
        redraw(&state, cx);
    }
    let top =
        |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).list().logical_scroll_top());
    let before = top(cx);
    reveals.set(true);
    redraw(&state, cx);
    assert_ne!(
        top(cx),
        before,
        "the comment asked to be scrolled into view"
    );
    cx.update(|_, cx| {
        let geometry = state.read(cx).geometry().borrow();
        let placed: Vec<_> = geometry
            .lines()
            .iter()
            .map(|line| (line.id.ix, line.text_bounds.top()))
            .collect();
        assert!(
            placed
                .windows(2)
                .all(|pair| pair[0].0 < pair[1].0 && pair[0].1 < pair[1].1),
            "every line is placed once, in order: {placed:?}"
        );
    });
}

#[gpui_kit::test]
fn voiceover_reads_and_finds_each_line_and_number(cx: &mut TestAppContext) {
    for mode in [DiffMode::Unified, DiffMode::Split] {
        let mut shown = Shown::open(mode, cx);
        shown.cx.simulate_accessibility_activation();
        shown.state.update(shown.cx, |_, cx| cx.notify());
        shown.draw();
        let tree = shown
            .cx
            .update(|window, _| window.debug_a11y_tree_json())
            .expect("an accessibility tree was built");
        for spoken in [
            r#""value": "    gamma(delta_one);""#,
            r#""description": "Modified line 2, added""#,
            r#""value": "    alpha(beta);""#,
            r#""description": "Original line 2, removed""#,
            r#""label": "Select Modified line 2""#,
            r#""label": "Select Original line 2""#,
        ] {
            assert_eq!(
                tree.matches(spoken).count(),
                1,
                "{mode:?}: {spoken} in {tree}"
            );
        }
        assert!(!tree.contains(r#""role": "Group""#), "{mode:?}: {tree}");
    }
}

#[gpui_kit::test]
fn voiceover_reaches_the_comment_button_between_the_numbers_and_the_code(cx: &mut TestAppContext) {
    let mut shown = Shown::open(DiffMode::Unified, cx);
    shown.with_comment_lane();
    shown.cx.simulate_accessibility_activation();
    shown.draw();
    let tree = shown
        .cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("an accessibility tree was built");
    let id_of = |said: &str| {
        let before = &tree[..tree
            .find(said)
            .unwrap_or_else(|| panic!("no {said} in {tree}"))];
        before
            .lines()
            .rev()
            .find_map(|line| {
                line.trim()
                    .strip_suffix("\": {")
                    .filter(|id| id.len() < 5 && !id.contains("aria"))
            })
            .expect("the node has an id")
            .trim_start_matches('"')
            .to_owned()
    };
    let order = [
        id_of("Select Modified line 1"),
        id_of("Comment here"),
        id_of(r#""description": "Modified line 1""#),
    ]
    .map(|id| format!("\"{id}\""))
    .join(",");
    let compact: String = tree.split_whitespace().collect();
    assert!(compact.contains(&order), "{order} in {tree}");
}

#[gpui_kit::test]
fn a_unified_row_numbers_only_the_side_it_shows(cx: &mut TestAppContext) {
    let mut shown = Shown::open(DiffMode::Unified, cx);
    shown.cx.simulate_accessibility_activation();
    shown.state.update(shown.cx, |_, cx| cx.notify());
    shown.draw();
    let tree = shown
        .cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("an accessibility tree was built");
    for (label, count) in [
        ("Select Modified line 1", 1),
        ("Select Original line 1", 0),
        ("Select Original line 2", 1),
        ("Select Modified line 2", 1),
        ("Select Modified line 4", 1),
        ("Select Original line 4", 0),
    ] {
        assert_eq!(
            tree.matches(&format!(r#""label": "{label}""#)).count(),
            count,
            "{label} in {tree}"
        );
    }
    assert_eq!(
        tree.matches(r#""label": "Select "#).count(),
        5,
        "one number per row: {tree}"
    );
}

#[gpui_kit::test]
fn unified_code_starts_as_far_in_as_a_split_column(cx: &mut TestAppContext) {
    let starts = [DiffMode::Unified, DiffMode::Split].map(|mode| {
        let mut shown = Shown::open(mode, cx);
        shown.text_at(DiffSide::Original, 2, 0).x
    });
    assert_eq!(starts[0], starts[1]);
}

#[gpui_kit::test]
fn an_unchanged_row_describes_its_own_side_while_old_text_is_selected(cx: &mut TestAppContext) {
    let mut shown = Shown::open(DiffMode::Unified, cx);
    shown.with_comment_lane();
    let from = shown.text_at(DiffSide::Original, 2, 4);
    let to = shown.text_at(DiffSide::Modified, 1, 0);
    shown.drag(from, to);
    shown.cx.simulate_accessibility_activation();
    shown.state.update(shown.cx, |_, cx| cx.notify());
    shown.draw();
    let tree = shown
        .cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("an accessibility tree was built");
    assert!(
        shown.cx.update(|_, cx| shown
            .state
            .read(cx)
            .geometry()
            .borrow()
            .lines()
            .iter()
            .any(|line| line.id.side == DiffSide::Original && line.id.ix == 0)),
        "the unchanged row shows its old text while old text is selected"
    );
    assert_eq!(
        tree.matches(r#""description": "Modified line 1""#).count(),
        1,
        "{tree}"
    );
    assert!(
        !tree.contains(r#""description": "Original line 1""#),
        "{tree}"
    );
}
