use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonGroup, ButtonVariants};
use gpui_kit::component::diff::{
    Diff, DiffAnnotation, DiffChangeIndicator, DiffEvent, DiffFile, DiffGutterMarker,
    DiffHoverHighlight, DiffLinePosition, DiffLineRange, DiffMode, DiffSide, DiffState,
};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::tree::TreeState;
use gpui_kit::component::{ActiveTheme, Disableable, Icon, Selectable, Sizable};
use gpui_kit::{
    AnyElement, App, AppContext, ClickEvent, Context, ElementId, Entity, IntoElement, MouseButton,
    MouseMoveEvent, MouseUpEvent, ParentElement, Role, SharedString, Styled, Subscription,
    TestSupportExt, WeakEntity, Window, div, prelude::*,
};

use obelus_protocol::Decision;

use crate::ui::QueueWindow;
use crate::ui::annotation::{LineAnchor, recorded_location};
use crate::ui::content::OpenDecision;
use crate::ui::decision_draft::DecisionDraft;
use crate::ui::file_change::FileChanges;
use crate::ui::file_filter::{FileFilterField, every_file_tree_item};
use crate::ui::line_number_selection::LineNumberSelection;
use crate::ui::marker_selection::MarkerSelection;
use crate::ui::recorded_decision::{finished_annotation, recorded_annotation};

pub struct ReviewDiff {
    state: Entity<DiffState>,
    file_tree: Entity<TreeState>,
    file_paths: Rc<[SharedString]>,
    file_filter: Option<FileFilterField>,
    file_changes: Rc<FileChanges>,
    marker_selection: MarkerSelection,
    line_number_selection: LineNumberSelection,
    _selection_kept_on_one_side: Subscription,
    _diff_follows_the_selected_file: Subscription,
}

impl ReviewDiff {
    pub fn new(files: Vec<DiffFile>, mode: DiffMode, cx: &mut App) -> Self {
        let file_paths: Rc<[SharedString]> = files.iter().map(DiffFile::path).cloned().collect();
        let file_tree = cx.new(|cx| TreeState::new(cx).items(every_file_tree_item(&file_paths)));
        let file_changes = Rc::new(FileChanges::of(&files));
        let state = cx.new(|cx| DiffState::new(files, cx).with_mode(mode));
        let selection_kept_on_one_side = cx.subscribe(&state, |state, event, cx| {
            if let DiffEvent::SelectionChanged(Some(range)) = event
                && range.side() != range.end_side()
            {
                state.update(cx, |state, cx| {
                    state.set_selected_lines(Some(restarted_at_its_end(range)), cx)
                });
            }
        });
        let diff_follows_the_selected_file = diff_follows_the_selected_file(&file_tree, &state, cx);
        Self {
            state,
            file_tree,
            file_paths,
            file_filter: None,
            file_changes,
            marker_selection: MarkerSelection::default(),
            line_number_selection: LineNumberSelection::default(),
            _selection_kept_on_one_side: selection_kept_on_one_side,
            _diff_follows_the_selected_file: diff_follows_the_selected_file,
        }
    }

    pub fn state(&self) -> &Entity<DiffState> {
        &self.state
    }

    pub fn file_tree(&self) -> &Entity<TreeState> {
        &self.file_tree
    }

    pub fn file_filter(&self) -> Option<&FileFilterField> {
        self.file_filter.as_ref()
    }

    pub fn prepare_file_filter(&mut self, window: &mut Window, cx: &mut App) {
        if self.file_filter.is_none() {
            let field = FileFilterField::new(&self.file_tree, self.file_paths.clone(), window, cx);
            self.file_filter = Some(field);
        }
    }

    pub fn file_changes(&self) -> &Rc<FileChanges> {
        &self.file_changes
    }

    fn view(&self) -> Diff {
        Diff::new(&self.state)
            .size_full()
            .change_indicator(DiffChangeIndicator::None)
    }

    pub fn show_as(&self, mode: DiffMode, cx: &mut App) {
        self.state.update(cx, |state, cx| state.set_mode(mode, cx));
    }

    pub fn show_every_carried_line(&self, cx: &mut App) {
        self.state
            .update(cx, |state, cx| state.set_context_lines(None, cx));
    }

    pub fn marker_moved_to(&mut self, line: &DiffLinePosition, cx: &mut App) -> bool {
        if !self.marker_selection.move_marker_to(line) {
            return false;
        }
        self.extend_marker_selection_to(line, cx);
        true
    }

    pub fn start_marker_selection(
        &mut self,
        line: &DiffLinePosition,
        extending: bool,
        cx: &mut App,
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
        if self.carries_every_line_of(&selected, cx) {
            self.select_lines(selected, cx);
        } else {
            let restarted = self.marker_selection.start(line);
            self.select_lines(restarted, cx);
        }
    }

    pub fn finish_marker_selection(&mut self, cx: &App) -> Option<LineAnchor> {
        if !self.marker_selection.finish() {
            return None;
        }
        self.selected_anchor(cx)
    }

    pub fn abandon_marker_selection(&mut self) {
        self.marker_selection.abandon();
    }

    pub fn follow_line_number_selection(
        &mut self,
        event: &DiffEvent,
        cx: &mut App,
    ) -> Option<LineAnchor> {
        if let DiffEvent::SelectionChanged(Some(selected)) = event
            && self.line_number_selection.is_pressed()
            && !self.carries_every_line_of(selected, cx)
        {
            self.select_lines(restarted_at_its_end(selected), cx);
        }
        if !self.line_number_selection.follow(event) {
            return None;
        }
        self.selected_anchor(cx)
    }

    fn selected_anchor(&self, cx: &App) -> Option<LineAnchor> {
        let diff = self.state.read(cx);
        let selected = diff.selected_lines()?;
        let file = diff
            .files()
            .iter()
            .find(|file| file.path() == selected.path())?;
        LineAnchor::of(&selected, file, &diff.selected_text(cx))
    }

    fn carries_every_line_of(&self, lines: &DiffLineRange, cx: &App) -> bool {
        if lines.side() != lines.end_side() {
            return false;
        }
        let diff = self.state.read(cx);
        let (first, last) = (
            lines.start().min(lines.end()),
            lines.start().max(lines.end()),
        );
        (first..=last).all(|line| {
            diff.has_line(&DiffLinePosition::new(
                lines.path().clone(),
                lines.side(),
                line,
            ))
        })
    }

    fn select_lines(&self, lines: DiffLineRange, cx: &mut App) {
        self.state
            .update(cx, |state, cx| state.set_selected_lines(Some(lines), cx));
    }

    fn start_comment_marker(&self) -> DiffGutterMarker {
        let line = self
            .marker_selection
            .marker_line()
            .cloned()
            .unwrap_or_else(no_line_keeps_the_marker_lane);
        DiffGutterMarker::new("start-comment", line)
    }
}

fn diff_follows_the_selected_file(
    file_tree: &Entity<TreeState>,
    diff: &Entity<DiffState>,
    cx: &mut App,
) -> Subscription {
    let diff = diff.clone();
    let mut followed: Option<SharedString> = None;
    cx.observe(file_tree, move |file_tree, cx| {
        let selected_file = file_tree
            .read(cx)
            .selected_item()
            .filter(|item| !item.is_folder())
            .map(|file| file.id.clone());
        if selected_file == followed {
            return;
        }
        followed = selected_file;
        if let Some(path) = &followed {
            diff.update(cx, |diff, cx| diff.scroll_to_file(path, cx));
        }
    })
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

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

struct AnnotationCard {
    location: SharedString,
    comment: Entity<TextareaState>,
    is_saved: bool,
    can_save: bool,
    save: ClickHandler,
    edit: ClickHandler,
    cancel: ClickHandler,
    remove: ClickHandler,
}

pub fn diff(
    review: &ReviewDiff,
    decision: Option<&OpenDecision>,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    div()
        .size_full()
        .child(annotated_diff(review, decision, cx))
        .into_any_element()
}

pub fn mode_toggle(shown: DiffMode, cx: &Context<QueueWindow>) -> impl IntoElement + use<> {
    let mode_button = |id: &'static str, label: &'static str, mode: DiffMode| {
        Button::new(id)
            .label(label)
            .selected(shown == mode)
            .on_click(cx.listener(move |queue_window, _: &ClickEvent, _, cx| {
                queue_window.show_diffs_as(mode, cx)
            }))
    };
    ButtonGroup::new("diff-mode")
        .outline()
        .small()
        .child(mode_button("unified-diff", "Unified", DiffMode::Unified))
        .child(mode_button("split-diff", "Split", DiffMode::Split))
}

fn annotated_diff(
    review: &ReviewDiff,
    decision: Option<&OpenDecision>,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    match decision {
        Some(OpenDecision::Drafting(draft)) => drafted_diff(review, draft, cx),
        Some(OpenDecision::Decided(decision)) => recorded_diff(review, decision, cx),
        None => review.view().into_any_element(),
    }
}

fn recorded_diff(review: &ReviewDiff, decision: &Decision, cx: &App) -> AnyElement {
    let files = review.state.read(cx).files();
    let mut placed = Vec::new();
    let mut unplaced = Vec::new();
    for (index, annotation) in decision.ruling.annotations.iter().enumerate() {
        let id = ElementId::from(("recorded-annotation", index));
        match LineAnchor::of_recorded(annotation, files)
            .filter(|anchor| review.carries_every_line_of(&anchor.diff_range(), cx))
        {
            Some(anchor) => placed.push((id, anchor, annotation.comment.clone())),
            None => unplaced.push(recorded_annotation(
                id,
                recorded_location(annotation),
                &annotation.comment,
                cx,
            )),
        }
    }
    let annotations: Vec<_> = placed
        .iter()
        .map(|(id, anchor, _)| DiffAnnotation::line(id.clone(), anchor.last_line()))
        .collect();
    let cards: HashMap<ElementId, (SharedString, String)> = placed
        .into_iter()
        .map(|(id, anchor, comment)| (id, (anchor.location(), comment)))
        .collect();
    let diff =
        review
            .view()
            .annotations(annotations)
            .render_annotation(move |annotation, _, cx| match cards.get(annotation.id()) {
                Some((location, comment)) => {
                    recorded_annotation(annotation.id().clone(), location.clone(), comment, cx)
                }
                None => div().into_any_element(),
            });
    div()
        .size_full()
        .flex()
        .flex_col()
        .when(!unplaced.is_empty(), |pane| {
            pane.child(
                div()
                    .id("unplaced-annotations")
                    .test_support()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child("Comments on lines this diff does not show"),
                    )
                    .children(unplaced),
            )
        })
        .child(div().flex_1().min_h_0().child(diff))
        .into_any_element()
}

fn drafted_diff(
    review: &ReviewDiff,
    draft: &DecisionDraft,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let diff = review.view();
    let editable = draft.is_editable();
    let cards: Rc<HashMap<ElementId, AnnotationCard>> = Rc::new(
        draft
            .annotations()
            .iter()
            .map(|annotation| {
                (
                    annotation.id.clone(),
                    AnnotationCard {
                        location: annotation.anchor.location(),
                        comment: annotation.comment.clone(),
                        is_saved: annotation.is_saved(),
                        can_save: annotation.can_save(cx),
                        save: annotation_listener(
                            annotation.id.clone(),
                            |queue_window, id, _, cx| queue_window.save_annotation(id, cx),
                            cx,
                        ),
                        edit: annotation_listener(
                            annotation.id.clone(),
                            QueueWindow::edit_annotation,
                            cx,
                        ),
                        cancel: annotation_listener(
                            annotation.id.clone(),
                            QueueWindow::cancel_annotation,
                            cx,
                        ),
                        remove: annotation_listener(
                            annotation.id.clone(),
                            |queue_window, id, _, cx| queue_window.remove_annotation(id, cx),
                            cx,
                        ),
                    },
                )
            })
            .collect(),
    );
    diff.annotations(draft.annotations().iter().map(|annotation| {
        DiffAnnotation::line(annotation.id.clone(), annotation.anchor.last_line())
    }))
    .render_annotation(move |annotation, _, cx| {
        annotation_card(annotation.id(), &cards, editable, cx)
    })
    .gutter_markers([review.start_comment_marker()])
    .render_gutter_marker({
        let queue_window = cx.weak_entity();
        move |marker, _, cx| {
            if editable {
                start_comment_button(marker, queue_window.clone(), cx).into_any_element()
            } else {
                div().into_any_element()
            }
        }
    })
    .when(editable, |diff| {
        let queue_window = cx.weak_entity();
        diff.hover_highlight(DiffHoverHighlight::LineNumber)
            .on_line_hover(move |line, _, cx| {
                if let Some(line) = line {
                    queue_window
                        .update(cx, |queue_window, cx| {
                            queue_window.hover_diff_line(line, cx)
                        })
                        .ok();
                }
            })
    })
    .map(|diff| {
        let finish = |queue_window: &mut QueueWindow,
                      _: &MouseUpEvent,
                      window: &mut Window,
                      cx: &mut Context<QueueWindow>| {
            queue_window.finish_marker_selection(window, cx)
        };
        div()
            .size_full()
            .on_mouse_up(MouseButton::Left, cx.listener(finish))
            .on_mouse_up_out(MouseButton::Left, cx.listener(finish))
            .on_mouse_move(cx.listener(|queue_window, event: &MouseMoveEvent, _, _| {
                if event.pressed_button != Some(MouseButton::Left) {
                    queue_window.abandon_marker_selection()
                }
            }))
            .child(diff)
    })
    .into_any_element()
}

fn start_comment_button(
    marker: &DiffGutterMarker,
    queue_window: WeakEntity<QueueWindow>,
    cx: &App,
) -> impl IntoElement + use<> {
    let line = marker.position().clone();
    let theme = cx.theme();
    div()
        .id("start-comment")
        .test_support()
        .role(Role::Button)
        .aria_label(SharedString::from(format!(
            "Comment on {} line {}",
            match line.side() {
                DiffSide::Original => "old",
                DiffSide::Modified => "new",
            },
            line.line()
        )))
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius)
        .bg(theme.primary)
        .text_color(theme.primary_foreground)
        .cursor_pointer()
        .opacity(0.)
        .group_hover("diff-line", |button| button.opacity(1.))
        .child(Icon::new(IconName::Plus).xsmall())
        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
            cx.stop_propagation();
            let extending = event.modifiers.shift;
            queue_window
                .update(cx, |queue_window, cx| {
                    queue_window.start_marker_selection(&line, extending, cx)
                })
                .ok();
        })
}

fn annotation_listener(
    id: ElementId,
    act: fn(&mut QueueWindow, &ElementId, &mut Window, &mut Context<QueueWindow>),
    cx: &Context<QueueWindow>,
) -> ClickHandler {
    Rc::new(
        cx.listener(move |queue_window, _: &ClickEvent, window, cx| {
            act(queue_window, &id, window, cx)
        }),
    )
}

fn annotation_card(
    id: &ElementId,
    cards: &HashMap<ElementId, AnnotationCard>,
    editable: bool,
    cx: &App,
) -> AnyElement {
    let Some(card) = cards.get(id) else {
        return div().into_any_element();
    };
    if card.is_saved {
        saved_card(card, editable, cx)
    } else {
        unsaved_card(card, editable, cx)
    }
}

fn unsaved_card(card: &AnnotationCard, editable: bool, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let (save, cancel) = (card.save.clone(), card.cancel.clone());
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_xs()
                .child(
                    div()
                        .text_color(theme.muted_foreground)
                        .child(card.location.clone()),
                )
                .child(
                    div()
                        .id("unsaved-comment")
                        .test_support()
                        .aria_label("Unsaved")
                        .px_1()
                        .rounded_sm()
                        .bg(theme.warning.opacity(0.25))
                        .text_color(theme.foreground)
                        .child("Unsaved"),
                ),
        )
        .child(
            div().id("annotation-comment").test_support().child(
                Textarea::new(&card.comment)
                    .aria_label(card.location.clone())
                    .disabled(!editable),
            ),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .gap_2()
                .child(
                    Button::new("cancel-annotation")
                        .label("Cancel")
                        .ghost()
                        .small()
                        .disabled(!editable)
                        .on_click(move |event, window, cx| cancel(event, window, cx)),
                )
                .child(
                    Button::new("save-annotation")
                        .label("Save")
                        .primary()
                        .small()
                        .disabled(!editable || !card.can_save)
                        .on_click(move |event, window, cx| save(event, window, cx)),
                ),
        )
        .into_any_element()
}

fn saved_card(card: &AnnotationCard, editable: bool, cx: &App) -> AnyElement {
    let (edit, remove) = (card.edit.clone(), card.remove.clone());
    let actions = div()
        .flex()
        .gap_1()
        .child(
            Button::new("edit-annotation")
                .label("Edit")
                .ghost()
                .xsmall()
                .disabled(!editable)
                .on_click(move |event, window, cx| edit(event, window, cx)),
        )
        .child(
            Button::new("remove-annotation")
                .label("Remove")
                .ghost()
                .xsmall()
                .disabled(!editable)
                .on_click(move |event, window, cx| remove(event, window, cx)),
        );
    finished_annotation(
        "saved-comment",
        card.location.clone(),
        card.comment.read(cx).value().as_ref(),
        Some(actions.into_any_element()),
        cx,
    )
}

pub fn unparsed_patch(source: &SharedString, error: &SharedString, cx: &App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .child(parse_error_banner(error, cx))
        .child(raw_patch(source, cx))
        .into_any_element()
}

fn parse_error_banner(error: &SharedString, cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    div()
        .id("patch-parse-error")
        .role(Role::Alert)
        .test_support()
        .aria_label(error.clone())
        .flex()
        .flex_col()
        .gap_1()
        .m_6()
        .mb_0()
        .p_3()
        .rounded_md()
        .border_1()
        .border_color(theme.warning)
        .bg(theme.warning.opacity(0.1))
        .child(
            div()
                .text_sm()
                .child("This patch could not be read as a diff, so it is shown as plain text."),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(error.clone()),
        )
}

fn raw_patch(source: &SharedString, cx: &App) -> impl IntoElement + use<> {
    div()
        .id("raw-patch")
        .test_support()
        .overflow_x_scroll()
        .p_6()
        .font_family(cx.theme().mono_font_family.clone())
        .text_sm()
        .whitespace_nowrap()
        .children(
            source
                .lines()
                .map(|line| div().child(SharedString::from(line.to_owned()))),
        )
}
