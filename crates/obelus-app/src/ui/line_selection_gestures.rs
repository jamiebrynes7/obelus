use gpui_kit::{App, Context, Entity, EventEmitter, SharedString, Subscription};
use obelus_diff::{DiffEvent, DiffLinePosition, DiffLineRange, DiffMode, DiffSide, DiffState};

use crate::ui::annotation::LineAnchor;
use crate::ui::line_number_press::{LineNumberPress, LineSelectionEnding};
use crate::ui::start_comment_drag::StartCommentDrag;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionDrag {
    Fresh,
    Extending,
}

pub struct LineSelectionGestures {
    state: Entity<DiffState>,
    hovered_line: Option<DiffLinePosition>,
    line_hover_batch: LineHoverBatch,
    keyboard_line_selection: Option<DiffLineRange>,
    start_comment_drag: StartCommentDrag,
    line_number_press: LineNumberPress,
    _follows_diff_line_selection: Subscription,
}

pub struct LineSelectionFinished(pub LineAnchor);

#[derive(Debug, Default, PartialEq)]
struct LineHoverBatch {
    entered_a_line: bool,
    left_a_line: bool,
}

pub struct LineSelectionGestureFollowers {
    pub _annotate: Subscription,
}

impl EventEmitter<LineSelectionFinished> for LineSelectionGestures {}

impl LineSelectionGestures {
    pub fn new(state: &Entity<DiffState>, cx: &mut Context<Self>) -> Self {
        let follows_diff_line_selection = cx.subscribe(state, |this, _, event, cx| {
            this.follow_diff_line_selection(event, cx)
        });
        Self {
            state: state.clone(),
            hovered_line: None,
            line_hover_batch: LineHoverBatch::default(),
            keyboard_line_selection: None,
            start_comment_drag: StartCommentDrag::default(),
            line_number_press: LineNumberPress::default(),
            _follows_diff_line_selection: follows_diff_line_selection,
        }
    }

    pub fn hovered_line(&self) -> DiffLinePosition {
        self.hovered_line
            .clone()
            .unwrap_or_else(no_line_keeps_the_start_comment_lane)
    }

    pub fn keyboard_line_selection(&self) -> Option<&DiffLineRange> {
        self.keyboard_line_selection.as_ref()
    }

    pub fn follow_line_hover(
        &mut self,
        line: Option<&DiffLinePosition>,
        cx: &mut Context<Self>,
    ) -> bool {
        let first_in_batch = self.line_hover_batch == LineHoverBatch::default();
        match line {
            Some(line) => {
                self.line_hover_batch.entered_a_line = true;
                self.hover_line(line, cx);
            }
            None => self.line_hover_batch.left_a_line = true,
        }
        first_in_batch
    }

    pub fn settle_line_hover(&mut self, cx: &mut Context<Self>) {
        let batch = std::mem::take(&mut self.line_hover_batch);
        if batch.left_a_line && !batch.entered_a_line && self.hovered_line.take().is_some() {
            cx.notify();
        }
    }

    pub fn finish_keyboard_line_selection(&mut self, cx: &mut Context<Self>) {
        if let Some(selected) = self.keyboard_line_selection.take() {
            self.reclaim_selected_text(selected, cx);
            self.finish_line_selection(cx);
            cx.notify();
        }
    }

    pub fn hover_line(&mut self, line: &DiffLinePosition, cx: &mut Context<Self>) {
        if self.hovered_line.as_ref() == Some(line) {
            return;
        }
        self.hovered_line = Some(line.clone());
        self.extend_start_comment_drag_to(line, cx);
        cx.notify();
    }

    pub fn drag_from_start_comment(
        &mut self,
        line: &DiffLinePosition,
        drag: SelectionDrag,
        cx: &mut Context<Self>,
    ) {
        let selection_start = match drag {
            SelectionDrag::Extending => self
                .state
                .read(cx)
                .line_selection()
                .map(|selected| selected.start_position()),
            SelectionDrag::Fresh => None,
        };
        let from = selection_start.unwrap_or_else(|| line.clone());
        if self.keyboard_line_selection.take().is_some() {
            cx.notify();
        }
        self.start_comment_drag.start(&from);
        self.extend_start_comment_drag_to(line, cx);
    }

    fn extend_start_comment_drag_to(&mut self, line: &DiffLinePosition, cx: &mut App) {
        let Some(selected) = self.start_comment_drag.extend_to(line) else {
            return;
        };
        if self.anchor_of(&selected, cx).is_some() {
            self.select_lines(selected, cx);
        } else {
            let restarted = self.start_comment_drag.start(line);
            self.select_lines(restarted, cx);
        }
    }

    pub fn finish_start_comment_drag(&mut self, cx: &mut Context<Self>) {
        if self.start_comment_drag.finish() {
            self.finish_line_selection(cx);
        }
    }

    pub fn abandon_start_comment_drag(&mut self) {
        self.start_comment_drag.abandon();
    }

    fn follow_diff_line_selection(&mut self, event: &DiffEvent, cx: &mut Context<Self>) {
        if let DiffEvent::LineSelectionChanged(Some(selected)) = event
            && self.line_number_press.is_pressed()
            && self.anchor_of(selected, cx).is_none()
        {
            self.select_lines(restarted_at_its_end(selected), cx);
        }
        let keyboard_line_selection = match self.line_number_press.follow(event) {
            Some(LineSelectionEnding::LineNumberDrag) => {
                self.finish_line_selection(cx);
                None
            }
            Some(LineSelectionEnding::Unpressed(selected)) => self
                .anchor_of(selected, cx)
                .is_some()
                .then(|| selected.clone()),
            None if lets_the_keyboard_line_selection_stand(event) => {
                return;
            }
            None => None,
        };
        if self.keyboard_line_selection != keyboard_line_selection {
            self.keyboard_line_selection = keyboard_line_selection;
            cx.notify();
        }
    }

    fn finish_line_selection(&self, cx: &mut Context<Self>) {
        if let Some(anchor) = self.anchor_of_line_selection(cx) {
            cx.emit(LineSelectionFinished(anchor));
        }
    }

    fn anchor_of_line_selection(&self, cx: &App) -> Option<LineAnchor> {
        let diff = self.state.read(cx);
        let selected = diff.line_selection()?;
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

    fn reclaim_selected_text(&self, lines: DiffLineRange, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.set_line_selection(None, cx);
            state.set_line_selection(Some(lines), cx);
        });
    }

    fn select_lines(&self, lines: DiffLineRange, cx: &mut App) {
        self.state
            .update(cx, |state, cx| state.set_line_selection(Some(lines), cx));
    }
}

fn restarted_at_its_end(lines: &DiffLineRange) -> DiffLineRange {
    DiffLineRange::single(lines.end_position())
}

fn lets_the_keyboard_line_selection_stand(event: &DiffEvent) -> bool {
    !matches!(
        event,
        DiffEvent::LineSelectionStarted(_) | DiffEvent::LineSelectionChanged(_)
    )
}

fn no_line_keeps_the_start_comment_lane() -> DiffLinePosition {
    DiffLinePosition::new(SharedString::default(), DiffSide::Modified, 0)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::{AppContext, TestAppContext};
    use obelus_diff::DiffFile;

    use super::*;

    const SOCKET: &str = include_str!("../../tests/fixtures/socket.patch");

    struct SelectingLines {
        state: Entity<DiffState>,
        line_selection_gestures: Entity<LineSelectionGestures>,
        finished: Rc<RefCell<Vec<Vec<DiffLinePosition>>>>,
        _follows_finished_line_selections: Subscription,
    }

    fn selecting_lines(mode: DiffMode, cx: &mut TestAppContext) -> SelectingLines {
        cx.update(|cx| {
            gpui_kit::init(cx);
            obelus_diff::init(cx);
            let files = DiffFile::parse(SOCKET).unwrap();
            let state = cx.new(|cx| DiffState::new(files, cx).with_mode(mode));
            let line_selection_gestures = cx.new(|cx| LineSelectionGestures::new(&state, cx));
            let finished = Rc::new(RefCell::new(Vec::new()));
            let follows_finished_line_selections = cx.subscribe(&line_selection_gestures, {
                let finished = finished.clone();
                move |_, LineSelectionFinished(anchor), _| {
                    finished.borrow_mut().push(anchor.every_line().collect());
                }
            });
            SelectingLines {
                state,
                line_selection_gestures,
                finished,
                _follows_finished_line_selections: follows_finished_line_selections,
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

    fn emit(selecting_lines: &SelectingLines, event: DiffEvent, cx: &mut TestAppContext) {
        cx.update(|cx| selecting_lines.state.update(cx, |_, cx| cx.emit(event)));
    }

    fn finished(selecting_lines: &SelectingLines) -> Vec<Vec<DiffLinePosition>> {
        selecting_lines.finished.borrow().clone()
    }

    #[gpui_kit::test]
    fn a_line_number_drag_finishes_one_line_selection_when_released(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);

        emit(
            &selecting_lines,
            DiffEvent::LineSelectionStarted(new_lines(4, 4)),
            cx,
        );
        cx.update(|cx| {
            selecting_lines.state.update(cx, |state, cx| {
                state.set_line_selection(Some(new_lines(4, 5)), cx)
            })
        });
        assert!(finished(&selecting_lines).is_empty());
        emit(
            &selecting_lines,
            DiffEvent::LineSelectionEnded(new_lines(4, 5)),
            cx,
        );
        emit(
            &selecting_lines,
            DiffEvent::LineSelectionEnded(new_lines(4, 5)),
            cx,
        );

        assert_eq!(finished(&selecting_lines), [[new_line(4), new_line(5)]]);
    }

    #[gpui_kit::test]
    fn a_start_comment_drag_finishes_one_line_selection_when_released(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);

        cx.update(|cx| {
            selecting_lines
                .line_selection_gestures
                .update(cx, |line_selection_gestures, cx| {
                    line_selection_gestures.drag_from_start_comment(
                        &new_line(4),
                        SelectionDrag::Fresh,
                        cx,
                    );
                    line_selection_gestures.hover_line(&new_line(5), cx);
                })
        });
        assert!(finished(&selecting_lines).is_empty());
        for _ in 0..2 {
            cx.update(|cx| {
                selecting_lines
                    .line_selection_gestures
                    .update(cx, LineSelectionGestures::finish_start_comment_drag)
            });
        }

        assert_eq!(finished(&selecting_lines), [[new_line(4), new_line(5)]]);
    }

    #[gpui_kit::test]
    fn releasing_an_abandoned_start_comment_drag_finishes_nothing(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);

        cx.update(|cx| {
            selecting_lines
                .line_selection_gestures
                .update(cx, |line_selection_gestures, cx| {
                    line_selection_gestures.drag_from_start_comment(
                        &new_line(4),
                        SelectionDrag::Fresh,
                        cx,
                    );
                    line_selection_gestures.abandon_start_comment_drag();
                    line_selection_gestures.finish_start_comment_drag(cx);
                })
        });

        assert!(finished(&selecting_lines).is_empty());
    }

    #[gpui_kit::test]
    fn a_split_line_number_drag_onto_the_other_side_starts_again_there(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Split, cx);
        let across_sides = new_lines(4, 5).with_end_side(DiffSide::Original);

        emit(
            &selecting_lines,
            DiffEvent::LineSelectionStarted(new_lines(4, 4)),
            cx,
        );
        emit(
            &selecting_lines,
            DiffEvent::LineSelectionChanged(Some(across_sides.clone())),
            cx,
        );
        emit(
            &selecting_lines,
            DiffEvent::LineSelectionEnded(across_sides),
            cx,
        );

        assert_eq!(finished(&selecting_lines), [[old_line(5)]]);
    }

    #[gpui_kit::test]
    fn hovering_redraws_only_when_the_line_changes(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);
        let redraws = Rc::new(RefCell::new(0));
        let _redraw = cx.update(|cx| {
            cx.observe(&selecting_lines.line_selection_gestures, {
                let redraws = redraws.clone();
                move |_, _| *redraws.borrow_mut() += 1
            })
        });

        for line in [4, 4, 5] {
            cx.update(|cx| {
                selecting_lines
                    .line_selection_gestures
                    .update(cx, |line_selection_gestures, cx| {
                        line_selection_gestures.hover_line(&new_line(line), cx)
                    })
            });
        }

        assert_eq!(*redraws.borrow(), 2);
    }

    fn select_from_the_keyboard(
        selecting_lines: &SelectingLines,
        lines: DiffLineRange,
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            selecting_lines.state.update(cx, |state, cx| {
                state.set_line_selection(Some(lines.clone()), cx);
                cx.emit(DiffEvent::LineSelectionEnded(lines));
            })
        });
    }

    fn keyboard_line_selection(
        selecting_lines: &SelectingLines,
        cx: &mut TestAppContext,
    ) -> Option<DiffLineRange> {
        cx.read(|cx| {
            selecting_lines
                .line_selection_gestures
                .read(cx)
                .keyboard_line_selection()
                .cloned()
        })
    }

    fn hovered_line(selecting_lines: &SelectingLines, cx: &mut TestAppContext) -> DiffLinePosition {
        cx.read(|cx| {
            selecting_lines
                .line_selection_gestures
                .read(cx)
                .hovered_line()
        })
    }

    fn update_gestures(
        selecting_lines: &SelectingLines,
        cx: &mut TestAppContext,
        update: impl FnOnce(&mut LineSelectionGestures, &mut Context<LineSelectionGestures>),
    ) {
        cx.update(|cx| selecting_lines.line_selection_gestures.update(cx, update));
    }

    #[gpui_kit::test]
    fn a_keyboard_line_selection_is_offered_for_a_comment(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);

        select_from_the_keyboard(&selecting_lines, new_lines(4, 6), cx);

        assert_eq!(
            keyboard_line_selection(&selecting_lines, cx),
            Some(new_lines(4, 6))
        );
        assert!(finished(&selecting_lines).is_empty());
    }

    #[gpui_kit::test]
    fn hovering_a_line_keeps_the_keyboard_line_selection_offered(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);
        select_from_the_keyboard(&selecting_lines, new_lines(4, 6), cx);

        hover_batch(&selecting_lines, &[Some(new_line(9)), None], cx);

        assert_eq!(
            keyboard_line_selection(&selecting_lines, cx),
            Some(new_lines(4, 6))
        );
    }

    #[gpui_kit::test]
    fn a_line_number_drag_withdraws_the_keyboard_line_selection(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);
        select_from_the_keyboard(&selecting_lines, new_lines(4, 6), cx);

        emit(
            &selecting_lines,
            DiffEvent::LineSelectionStarted(new_lines(2, 2)),
            cx,
        );
        cx.update(|cx| {
            selecting_lines.state.update(cx, |state, cx| {
                state.set_line_selection(Some(new_lines(2, 3)), cx)
            })
        });
        emit(
            &selecting_lines,
            DiffEvent::LineSelectionEnded(new_lines(2, 3)),
            cx,
        );

        assert_eq!(keyboard_line_selection(&selecting_lines, cx), None);
        assert_eq!(finished(&selecting_lines), [[new_line(2), new_line(3)]]);
    }

    #[gpui_kit::test]
    fn a_start_comment_drag_withdraws_the_keyboard_line_selection(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);
        select_from_the_keyboard(&selecting_lines, new_lines(4, 6), cx);

        update_gestures(&selecting_lines, cx, |gestures, cx| {
            gestures.drag_from_start_comment(&new_line(9), SelectionDrag::Fresh, cx)
        });

        assert_eq!(keyboard_line_selection(&selecting_lines, cx), None);
    }

    #[gpui_kit::test]
    fn clearing_the_line_selection_withdraws_the_keyboard_line_selection(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);
        select_from_the_keyboard(&selecting_lines, new_lines(4, 6), cx);

        emit(&selecting_lines, DiffEvent::LineSelectionChanged(None), cx);

        assert_eq!(keyboard_line_selection(&selecting_lines, cx), None);
    }

    #[gpui_kit::test]
    fn a_keyboard_line_selection_finishes_once(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);
        select_from_the_keyboard(&selecting_lines, new_lines(4, 5), cx);

        for _ in 0..2 {
            update_gestures(
                &selecting_lines,
                cx,
                LineSelectionGestures::finish_keyboard_line_selection,
            );
        }

        assert_eq!(finished(&selecting_lines), [[new_line(4), new_line(5)]]);
        assert_eq!(keyboard_line_selection(&selecting_lines, cx), None);
    }

    #[gpui_kit::test]
    fn finishing_without_a_keyboard_line_selection_finishes_nothing(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);
        update_gestures(&selecting_lines, cx, |gestures, cx| {
            gestures.hover_line(&new_line(4), cx)
        });

        update_gestures(
            &selecting_lines,
            cx,
            LineSelectionGestures::finish_keyboard_line_selection,
        );

        assert!(finished(&selecting_lines).is_empty());
    }

    fn hover_batch(
        selecting_lines: &SelectingLines,
        changes: &[Option<DiffLinePosition>],
        cx: &mut TestAppContext,
    ) {
        update_gestures(selecting_lines, cx, |gestures, cx| {
            for change in changes {
                gestures.follow_line_hover(change.as_ref(), cx);
            }
            gestures.settle_line_hover(cx);
        });
    }

    #[gpui_kit::test]
    fn moving_down_a_line_keeps_the_hovered_line(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);
        hover_batch(&selecting_lines, &[Some(new_line(4))], cx);

        hover_batch(&selecting_lines, &[Some(new_line(5)), None], cx);

        assert_eq!(hovered_line(&selecting_lines, cx), new_line(5));
    }

    #[gpui_kit::test]
    fn moving_up_a_line_keeps_the_hovered_line(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);
        hover_batch(&selecting_lines, &[Some(new_line(4))], cx);

        hover_batch(&selecting_lines, &[None, Some(new_line(3))], cx);

        assert_eq!(hovered_line(&selecting_lines, cx), new_line(3));
    }

    #[gpui_kit::test]
    fn leaving_the_lines_withdraws_the_hovered_line(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);
        hover_batch(&selecting_lines, &[Some(new_line(4))], cx);

        hover_batch(&selecting_lines, &[None], cx);

        assert_eq!(
            hovered_line(&selecting_lines, cx),
            no_line_keeps_the_start_comment_lane()
        );
    }

    #[gpui_kit::test]
    fn only_the_first_hover_change_of_a_batch_asks_to_be_settled(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Unified, cx);
        let mut firsts = Vec::new();

        update_gestures(&selecting_lines, cx, |gestures, cx| {
            firsts.push(gestures.follow_line_hover(Some(&new_line(5)), cx));
            firsts.push(gestures.follow_line_hover(None, cx));
            gestures.settle_line_hover(cx);
            firsts.push(gestures.follow_line_hover(None, cx));
        });

        assert_eq!(firsts, [true, false, true]);
    }

    #[gpui_kit::test]
    fn a_split_keyboard_line_selection_of_old_lines_is_offered(cx: &mut TestAppContext) {
        let selecting_lines = selecting_lines(DiffMode::Split, cx);
        let old_lines = DiffLineRange::new("src/socket.rs", DiffSide::Original, 4, 5);

        select_from_the_keyboard(&selecting_lines, old_lines.clone(), cx);

        assert_eq!(
            keyboard_line_selection(&selecting_lines, cx),
            Some(old_lines)
        );
    }
}
