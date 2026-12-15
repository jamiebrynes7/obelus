use gpui_kit::component::diff::{
    DiffEvent, DiffLinePosition, DiffLineRange, DiffMode, DiffSide, DiffState,
};
use gpui_kit::{App, Context, Entity, EventEmitter, SharedString, Subscription};

use crate::ui::annotation::LineAnchor;
use crate::ui::line_number_selection::LineNumberSelection;
use crate::ui::marker_selection::MarkerSelection;

pub struct SelectionGestures {
    state: Entity<DiffState>,
    marker_selection: MarkerSelection,
    line_number_selection: LineNumberSelection,
    _follows_line_number_selection: Subscription,
}

pub struct LinesSelected(pub LineAnchor);

pub struct SelectionGestureFollowers {
    pub _redraw: Subscription,
    pub _annotate: Subscription,
}

impl EventEmitter<LinesSelected> for SelectionGestures {}

impl SelectionGestures {
    pub fn new(state: &Entity<DiffState>, cx: &mut Context<Self>) -> Self {
        let follows_line_number_selection = cx.subscribe(state, |this, _, event, cx| {
            this.follow_line_number_selection(event, cx)
        });
        Self {
            state: state.clone(),
            marker_selection: MarkerSelection::default(),
            line_number_selection: LineNumberSelection::default(),
            _follows_line_number_selection: follows_line_number_selection,
        }
    }

    pub fn marker_line(&self) -> DiffLinePosition {
        self.marker_selection
            .marker_line()
            .cloned()
            .unwrap_or_else(no_line_keeps_the_marker_lane)
    }

    pub fn move_marker_to(&mut self, line: &DiffLinePosition, cx: &mut Context<Self>) {
        if !self.marker_selection.move_marker_to(line) {
            return;
        }
        self.extend_marker_selection_to(line, cx);
        cx.notify();
    }

    pub fn start_marker_selection(
        &mut self,
        line: &DiffLinePosition,
        extending: bool,
        cx: &mut Context<Self>,
    ) {
        let from = extending
            .then(|| self.state.read(cx).selected_lines())
            .flatten()
            .map(|selected| {
                DiffLinePosition::new(selected.path().clone(), selected.side(), selected.start())
            })
            .unwrap_or_else(|| line.clone());
        self.marker_selection.start(&from);
        self.extend_marker_selection_to(line, cx);
    }

    fn extend_marker_selection_to(&mut self, line: &DiffLinePosition, cx: &mut App) {
        let Some(selected) = self.marker_selection.extend_to(line) else {
            return;
        };
        if self.anchor_of(&selected, cx).is_some() {
            self.select_lines(selected, cx);
        } else {
            let restarted = self.marker_selection.start(line);
            self.select_lines(restarted, cx);
        }
    }

    pub fn finish_marker_selection(&mut self, cx: &mut Context<Self>) {
        if self.marker_selection.finish() {
            self.finish_selection(cx);
        }
    }

    pub fn abandon_marker_selection(&mut self) {
        self.marker_selection.abandon();
    }

    fn follow_line_number_selection(&mut self, event: &DiffEvent, cx: &mut Context<Self>) {
        if let DiffEvent::SelectionChanged(Some(selected)) = event
            && self.line_number_selection.is_pressed()
            && self.anchor_of(selected, cx).is_none()
        {
            self.select_lines(restarted_at_its_end(selected), cx);
        }
        if self.line_number_selection.follow(event) {
            self.finish_selection(cx);
        }
    }

    fn finish_selection(&self, cx: &mut Context<Self>) {
        if let Some(anchor) = self.selected_anchor(cx) {
            cx.emit(LinesSelected(anchor));
        }
    }

    fn selected_anchor(&self, cx: &App) -> Option<LineAnchor> {
        let diff = self.state.read(cx);
        let selected = diff.selected_lines()?;
        let anchor = self.anchor_of(&selected, cx)?;
        Some(anchor.quoting(&diff.selected_text(cx)))
    }

    fn anchor_of(&self, lines: &DiffLineRange, cx: &App) -> Option<LineAnchor> {
        let diff = self.state.read(cx);
        if lines.side() != lines.end_side() && diff.mode() != DiffMode::Unified {
            return None;
        }
        let file = diff
            .files()
            .iter()
            .find(|file| file.path() == lines.path())?;
        LineAnchor::of(lines, file, |line| diff.has_line(line))
    }

    fn select_lines(&self, lines: DiffLineRange, cx: &mut App) {
        self.state
            .update(cx, |state, cx| state.set_selected_lines(Some(lines), cx));
    }
}

fn restarted_at_its_end(lines: &DiffLineRange) -> DiffLineRange {
    DiffLineRange::new(
        lines.path().clone(),
        lines.end_side(),
        lines.end(),
        lines.end(),
    )
}

fn no_line_keeps_the_marker_lane() -> DiffLinePosition {
    DiffLinePosition::new(SharedString::default(), DiffSide::Modified, 0)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::component::diff::DiffFile;
    use gpui_kit::{AppContext, TestAppContext};

    use super::*;

    const SOCKET: &str = include_str!("../../tests/fixtures/socket.patch");

    struct Selecting {
        state: Entity<DiffState>,
        selection_gestures: Entity<SelectionGestures>,
        finished: Rc<RefCell<Vec<Vec<DiffLinePosition>>>>,
        _follows_selections: Subscription,
    }

    fn selecting(mode: DiffMode, cx: &mut TestAppContext) -> Selecting {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let files = DiffFile::parse(SOCKET).unwrap();
            let state = cx.new(|cx| DiffState::new(files, cx).with_mode(mode));
            let selection_gestures = cx.new(|cx| SelectionGestures::new(&state, cx));
            let finished = Rc::new(RefCell::new(Vec::new()));
            let follows_selections = cx.subscribe(&selection_gestures, {
                let finished = finished.clone();
                move |_, LinesSelected(anchor), _| {
                    finished.borrow_mut().push(anchor.every_line().collect());
                }
            });
            Selecting {
                state,
                selection_gestures,
                finished,
                _follows_selections: follows_selections,
            }
        })
    }

    fn new_line(line: usize) -> DiffLinePosition {
        DiffLinePosition::new("src/socket.rs", DiffSide::Modified, line)
    }

    fn old_line(line: usize) -> DiffLinePosition {
        DiffLinePosition::new("src/socket.rs", DiffSide::Original, line)
    }

    fn new_lines(from: usize, to: usize) -> DiffLineRange {
        DiffLineRange::new("src/socket.rs", DiffSide::Modified, from, to)
    }

    fn emit(selecting: &Selecting, event: DiffEvent, cx: &mut TestAppContext) {
        cx.update(|cx| selecting.state.update(cx, |_, cx| cx.emit(event)));
    }

    fn finished(selecting: &Selecting) -> Vec<Vec<DiffLinePosition>> {
        selecting.finished.borrow().clone()
    }

    #[gpui_kit::test]
    fn a_line_number_drag_finishes_one_selection_when_released(cx: &mut TestAppContext) {
        let selecting = selecting(DiffMode::Unified, cx);

        emit(&selecting, DiffEvent::SelectionStarted(new_lines(4, 4)), cx);
        cx.update(|cx| {
            selecting.state.update(cx, |state, cx| {
                state.set_selected_lines(Some(new_lines(4, 5)), cx)
            })
        });
        assert!(finished(&selecting).is_empty());
        emit(&selecting, DiffEvent::SelectionEnded(new_lines(4, 5)), cx);
        emit(&selecting, DiffEvent::SelectionEnded(new_lines(4, 5)), cx);

        assert_eq!(finished(&selecting), [[new_line(4), new_line(5)]]);
    }

    #[gpui_kit::test]
    fn a_marker_drag_finishes_one_selection_when_released(cx: &mut TestAppContext) {
        let selecting = selecting(DiffMode::Unified, cx);

        cx.update(|cx| {
            selecting
                .selection_gestures
                .update(cx, |selection_gestures, cx| {
                    selection_gestures.start_marker_selection(&new_line(4), false, cx);
                    selection_gestures.move_marker_to(&new_line(5), cx);
                })
        });
        assert!(finished(&selecting).is_empty());
        for _ in 0..2 {
            cx.update(|cx| {
                selecting
                    .selection_gestures
                    .update(cx, SelectionGestures::finish_marker_selection)
            });
        }

        assert_eq!(finished(&selecting), [[new_line(4), new_line(5)]]);
    }

    #[gpui_kit::test]
    fn releasing_an_abandoned_marker_drag_finishes_nothing(cx: &mut TestAppContext) {
        let selecting = selecting(DiffMode::Unified, cx);

        cx.update(|cx| {
            selecting
                .selection_gestures
                .update(cx, |selection_gestures, cx| {
                    selection_gestures.start_marker_selection(&new_line(4), false, cx);
                    selection_gestures.abandon_marker_selection();
                    selection_gestures.finish_marker_selection(cx);
                })
        });

        assert!(finished(&selecting).is_empty());
    }

    #[gpui_kit::test]
    fn a_split_line_number_drag_onto_the_other_side_starts_again_there(cx: &mut TestAppContext) {
        let selecting = selecting(DiffMode::Split, cx);
        let across_sides = new_lines(4, 5).with_end_side(DiffSide::Original);

        emit(&selecting, DiffEvent::SelectionStarted(new_lines(4, 4)), cx);
        emit(
            &selecting,
            DiffEvent::SelectionChanged(Some(across_sides.clone())),
            cx,
        );
        emit(&selecting, DiffEvent::SelectionEnded(across_sides), cx);

        assert_eq!(finished(&selecting), [[old_line(5)]]);
    }

    #[gpui_kit::test]
    fn moving_the_marker_redraws_only_when_its_line_changes(cx: &mut TestAppContext) {
        let selecting = selecting(DiffMode::Unified, cx);
        let redraws = Rc::new(RefCell::new(0));
        let _redraw = cx.update(|cx| {
            cx.observe(&selecting.selection_gestures, {
                let redraws = redraws.clone();
                move |_, _| *redraws.borrow_mut() += 1
            })
        });

        for line in [4, 4, 5] {
            cx.update(|cx| {
                selecting
                    .selection_gestures
                    .update(cx, |selection_gestures, cx| {
                        selection_gestures.move_marker_to(&new_line(line), cx)
                    })
            });
        }

        assert_eq!(*redraws.borrow(), 2);
    }
}
