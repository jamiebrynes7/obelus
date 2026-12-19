use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonGroup};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::tree::TreeState;
use gpui_kit::component::{ActiveTheme, Disableable, Icon, Selectable, Sizable};
use gpui_kit::{
    AnyElement, App, AppContext, ClickEvent, Context, Div, ElementId, Entity, FocusHandle,
    IntoElement, MouseButton, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Role,
    SharedString, Stateful, Styled, Subscription, TestSupportExt, WeakEntity, Window, div,
    prelude::*, px,
};
use obelus_diff::{
    Diff, DiffAnnotation, DiffFile, DiffGutterMarker, DiffHoverHighlight, DiffLinePosition,
    DiffLineRange, DiffMode, DiffSide, DiffSpanHighlight, DiffState,
};

use obelus_protocol::{Decision, SessionSummary};

use crate::ui::QueueWindow;
use crate::ui::annotation::{LineAnchor, recorded_location};
use crate::ui::annotation_card::AnnotationCard;
use crate::ui::annotation_id::AnnotationId;
use crate::ui::content::OpenDecision;
use crate::ui::decision_draft::DecisionDraft;
use crate::ui::file_change::FileChanges;
use crate::ui::file_filter::FileFilterField;
use crate::ui::file_tree_items::files_in_tree_order;
use crate::ui::file_tree_source::{FileTreeSource, root_items};
use crate::ui::find_query::FindQuery;
use crate::ui::finished_annotation::{Frame, recorded_annotation};
use crate::ui::line_selection_gestures::{LineSelectionGestureFollowers, LineSelectionGestures};
use crate::ui::matches::{Findable, MatchColors, MatchCount, Matches};
use crate::ui::review_panes::ReviewPanes;
use crate::ui::reviewed_files::ReviewedFiles;
use crate::ui::step_direction::StepDirection;

const HEADER_SUFFIX_TRAILING_MARGIN: Pixels = px(8.);
pub const START_COMMENT: &str = "start-comment";
pub const COMMENT_ON_LINE_SELECTION: &str = "comment-on-line-selection";

#[derive(Clone, Copy)]
pub enum ShownLines {
    AroundChanges,
    EveryCarried,
}

impl ShownLines {
    pub fn of(session: &SessionSummary) -> Self {
        if session.is_pending() {
            Self::AroundChanges
        } else {
            Self::EveryCarried
        }
    }
}

pub struct ReviewDiff {
    state: Entity<DiffState>,
    file_paths: Rc<[SharedString]>,
    file_filter: Option<FileFilterField>,
    panes: Option<ReviewPanes>,
    file_changes: Rc<FileChanges>,
    file_tree_source: FileTreeSource,
    line_selection_gestures: Entity<LineSelectionGestures>,
    start_comment_focus: FocusHandle,
    followers: Option<LineSelectionGestureFollowers>,
    matches: Matches<DiffSpanHighlight>,
    _diff_follows_the_selected_file: Subscription,
}

impl ReviewDiff {
    pub fn new(
        files: Vec<DiffFile>,
        mode: DiffMode,
        shown_lines: ShownLines,
        reviewed_files: &ReviewedFiles,
        cx: &mut App,
    ) -> Self {
        let file_changes = Rc::new(FileChanges::of(&files));
        let file_tree_source = FileTreeSource::new(
            files.iter().map(DiffFile::path).cloned().collect(),
            file_changes.clone(),
            cx,
        );
        let files = in_tree_order(files, file_tree_source.tree(), cx);
        let file_paths: Rc<[SharedString]> = files.iter().map(DiffFile::path).cloned().collect();
        let first_file = file_paths.first().cloned();
        let state = cx.new(|cx| {
            let state = DiffState::new(files, cx).with_mode(mode);
            let mut state = match shown_lines {
                ShownLines::AroundChanges => state,
                ShownLines::EveryCarried => state.with_context_lines(None),
            };
            state.set_files_collapsed(reviewed_files.paths().cloned(), true, cx);
            if let Some(first_file) = first_file {
                state.scroll_to_file(&first_file, cx);
            }
            state
        });
        let diff_follows_the_selected_file =
            diff_follows_the_selected_file(file_tree_source.tree(), &state, cx);
        let line_selection_gestures = cx.new(|cx| LineSelectionGestures::new(&state, cx));
        Self {
            state,
            file_paths,
            file_filter: None,
            panes: None,
            file_changes,
            file_tree_source,
            line_selection_gestures,
            start_comment_focus: cx.focus_handle().tab_stop(true),
            followers: None,
            matches: Matches::default(),
            _diff_follows_the_selected_file: diff_follows_the_selected_file,
        }
    }

    pub fn state(&self) -> &Entity<DiffState> {
        &self.state
    }

    pub fn file_tree(&self) -> &Entity<TreeState> {
        self.file_tree_source.tree()
    }

    pub fn file_filter(&self) -> Option<&FileFilterField> {
        self.file_filter.as_ref()
    }

    pub fn prepare_file_filter(&mut self, window: &mut Window, cx: &mut App) {
        if self.file_filter.is_none() {
            let field = FileFilterField::new(self.file_tree_source.clone(), window, cx);
            self.file_filter = Some(field);
        }
    }

    pub fn prepare_panes(&mut self, cx: &mut Context<QueueWindow>) {
        if self.panes.is_none() {
            self.panes = Some(ReviewPanes::new(cx));
        }
    }

    pub fn panes(&self) -> Option<&ReviewPanes> {
        self.panes.as_ref()
    }

    pub fn file_tree_source(&self) -> &FileTreeSource {
        &self.file_tree_source
    }

    pub fn file_changes(&self) -> &Rc<FileChanges> {
        &self.file_changes
    }

    fn view(&self, header_suffix: Option<HeaderSuffix>) -> Diff {
        Diff::new(&self.state)
            .size_full()
            .when_some(header_suffix, |diff, suffix| {
                diff.render_header_suffix(move |file, _, cx| suffix(file, cx))
            })
            .span_highlights(self.matches.iter().cloned())
    }

    #[cfg(test)]
    pub fn match_backgrounds(&self) -> Vec<Option<gpui_kit::Hsla>> {
        self.matches
            .iter()
            .map(DiffSpanHighlight::background)
            .collect()
    }

    fn highlight_every_match(&mut self, cx: &App) {
        let colors = MatchColors::of(cx.theme());
        let total = self.matches.count().map_or(0, |count| count.total);
        for index in 0..total {
            highlight_match(&mut self.matches, index, colors);
        }
    }

    fn reveal_current_match(&self, cx: &mut App) {
        if let Some(current) = self.matches.current() {
            let line = current.position().clone();
            self.state
                .update(cx, |state, cx| state.scroll_to_line(line, cx));
        }
    }

    pub fn show_as(&self, mode: DiffMode, cx: &mut App) {
        self.state.update(cx, |state, cx| state.set_mode(mode, cx));
    }

    pub fn set_files_collapsed(
        &self,
        paths: impl IntoIterator<Item = SharedString>,
        collapsed: bool,
        cx: &mut App,
    ) {
        self.state.update(cx, |state, cx| {
            state.set_files_collapsed(paths, collapsed, cx)
        });
    }

    pub fn file_paths(&self) -> &[SharedString] {
        &self.file_paths
    }

    pub fn show_every_carried_line_from_the_top(&self, cx: &mut App) {
        if self.state.read(cx).context_lines().is_none() {
            return;
        }
        self.state
            .update(cx, |state, cx| state.set_context_lines(None, cx));
        self.scroll_to_first_file_header(cx);
    }

    fn scroll_to_first_file_header(&self, cx: &mut App) {
        let Some(first) = self.file_paths.first() else {
            return;
        };
        self.state
            .update(cx, |state, cx| state.scroll_to_file(first, cx));
    }

    pub fn line_selection_gestures(&self) -> &Entity<LineSelectionGestures> {
        &self.line_selection_gestures
    }

    pub fn follow_line_selection_gestures_once(
        &mut self,
        follow: impl FnOnce(&Entity<LineSelectionGestures>) -> LineSelectionGestureFollowers,
    ) {
        if self.followers.is_none() {
            self.followers = Some(follow(&self.line_selection_gestures));
        }
    }

    fn gutter_markers(&self, cx: &App) -> Vec<DiffGutterMarker> {
        let line_selection_gestures = self.line_selection_gestures.read(cx);
        let keyboard_line_selection =
            line_selection_gestures
                .keyboard_line_selection()
                .map(|selected| {
                    DiffGutterMarker::new(
                        COMMENT_ON_LINE_SELECTION,
                        DiffLinePosition::new(
                            selected.path().clone(),
                            selected.end_side(),
                            selected.end(),
                        ),
                    )
                    .with_label(comment_on_lines_label(selected))
                });
        let hovered_line = line_selection_gestures.hovered_line();
        let hovered = DiffGutterMarker::new(START_COMMENT, hovered_line.clone()).with_label(
            comment_on_lines_label(&DiffLineRange::new(
                hovered_line.path().clone(),
                hovered_line.side(),
                hovered_line.line(),
                hovered_line.line(),
            )),
        );
        keyboard_line_selection
            .into_iter()
            .chain([hovered])
            .collect()
    }
}

impl Findable for ReviewDiff {
    fn find(&mut self, query: &FindQuery, cx: &mut App) {
        let matches = self
            .state
            .read(cx)
            .files()
            .iter()
            .flat_map(DiffFile::source_lines)
            .flat_map(|(line, text)| {
                query
                    .matches_in(text)
                    .into_iter()
                    .map(move |range| DiffSpanHighlight::new(line.clone(), range))
            })
            .collect();
        self.matches = Matches::new(matches);
        self.highlight_every_match(cx);
        self.reveal_current_match(cx);
    }

    fn step(&mut self, direction: StepDirection, cx: &mut App) {
        if let Some(stepped) = self.matches.step(direction) {
            let colors = MatchColors::of(cx.theme());
            for index in stepped.touched() {
                highlight_match(&mut self.matches, index, colors);
            }
        }
        self.reveal_current_match(cx);
    }

    fn clear_matches(&mut self, _: &mut App) {
        self.matches = Matches::default();
    }

    fn recolor(&mut self, cx: &mut App) {
        self.highlight_every_match(cx);
    }

    fn match_count(&self) -> Option<MatchCount> {
        self.matches.count()
    }
}

fn highlight_match(matches: &mut Matches<DiffSpanHighlight>, index: usize, colors: MatchColors) {
    matches.restyle(index, |found, is_current| {
        *found = found.clone().with_background(colors.background(is_current));
    });
}

fn in_tree_order(mut files: Vec<DiffFile>, tree: &Entity<TreeState>, cx: &App) -> Vec<DiffFile> {
    let position_in_tree: HashMap<&SharedString, usize> =
        files_in_tree_order(root_items(tree.read(cx)))
            .into_iter()
            .enumerate()
            .map(|(position, path)| (path, position))
            .collect();
    files.sort_by_key(|file| position_in_tree[file.path()]);
    files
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
        None => review.view(None).into_any_element(),
    }
}

fn recorded_diff(review: &ReviewDiff, decision: &Decision, cx: &App) -> AnyElement {
    let state = review.state.read(cx);
    let mut placed = Vec::new();
    let mut unplaced = Vec::new();
    for (index, annotation) in decision.ruling.annotations.iter().enumerate() {
        let id = ElementId::from(AnnotationId::Recorded(index));
        match LineAnchor::of_recorded(annotation, state.files(), |line| state.has_line(line)) {
            Some(anchor) => placed.push((id, anchor, annotation.comment.clone())),
            None => unplaced.push(recorded_annotation(
                id,
                Some(recorded_location(annotation)),
                &annotation.comment,
                Frame::Card,
                cx,
            )),
        }
    }
    let annotations: Vec<_> = placed
        .iter()
        .map(|(id, anchor, _)| DiffAnnotation::line(id.clone(), anchor.last_line().clone()))
        .collect();
    let cards: HashMap<ElementId, (SharedString, String)> = placed
        .into_iter()
        .map(|(id, anchor, comment)| (id, (anchor.location(), comment)))
        .collect();
    let diff = review
        .view(None)
        .annotations(annotations)
        .render_annotation(move |annotation, _, cx| match cards.get(annotation.id()) {
            Some((location, comment)) => recorded_annotation(
                annotation.id().clone(),
                Some(location.clone()),
                comment,
                Frame::Card,
                cx,
            ),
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
    let editable = draft.is_editable();
    let diff = review.view(Some(reviewed_checkbox_suffix(draft, editable, cx)));
    let cards: Rc<HashMap<ElementId, AnnotationCard>> = Rc::new(
        draft
            .annotations()
            .iter()
            .filter_map(|annotation| {
                let location = annotation.anchor.on_diff()?.location();
                let card = AnnotationCard::of(annotation, Some(location), cx);
                Some((ElementId::from(annotation.id), card))
            })
            .collect(),
    );
    diff.annotations(draft.annotations().iter().filter_map(|annotation| {
        let lines = annotation.anchor.on_diff()?;
        Some(DiffAnnotation::line(
            annotation.id,
            lines.last_line().clone(),
        ))
    }))
    .render_annotation(move |annotation, _, cx| match cards.get(annotation.id()) {
        Some(card) => card.render(editable, Frame::Card, cx),
        None => div().into_any_element(),
    })
    .gutter_markers(review.gutter_markers(cx))
    .render_gutter_marker({
        let line_selection_gestures = review.line_selection_gestures().clone();
        let focus = review.start_comment_focus.clone();
        move |marker, _, cx| {
            if !editable {
                div().into_any_element()
            } else if *marker.id() == ElementId::from(COMMENT_ON_LINE_SELECTION) {
                comment_on_line_selection_button(
                    marker,
                    line_selection_gestures.clone(),
                    &focus,
                    cx,
                )
                .into_any_element()
            } else {
                start_comment_button(marker, line_selection_gestures.clone(), cx).into_any_element()
            }
        }
    })
    .when(editable, |diff| {
        let line_selection_gestures = review.line_selection_gestures().clone();
        diff.hover_highlight(DiffHoverHighlight::LineNumber)
            .on_line_hover(move |line, window, cx| {
                let first_in_batch =
                    line_selection_gestures.update(cx, |line_selection_gestures, cx| {
                        line_selection_gestures.follow_line_hover(line, cx)
                    });
                if first_in_batch {
                    let line_selection_gestures = line_selection_gestures.clone();
                    window.defer(cx, move |_, cx| {
                        line_selection_gestures.update(cx, LineSelectionGestures::settle_line_hover)
                    });
                }
            })
    })
    .map(|diff| {
        let finish = {
            let line_selection_gestures = review.line_selection_gestures().clone();
            move |_: &MouseUpEvent, _: &mut Window, cx: &mut App| {
                line_selection_gestures.update(cx, LineSelectionGestures::finish_start_comment_drag)
            }
        };
        let line_selection_gestures = review.line_selection_gestures().clone();
        div()
            .size_full()
            .on_mouse_up(MouseButton::Left, finish.clone())
            .on_mouse_up_out(MouseButton::Left, finish)
            .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                if event.pressed_button != Some(MouseButton::Left) {
                    line_selection_gestures.update(cx, |line_selection_gestures, _| {
                        line_selection_gestures.abandon_start_comment_drag()
                    })
                }
            })
            .child(diff)
    })
    .into_any_element()
}

type HeaderSuffix = Rc<dyn Fn(&DiffFile, &mut App) -> AnyElement>;

fn reviewed_checkbox_suffix(
    draft: &DecisionDraft,
    editable: bool,
    cx: &Context<QueueWindow>,
) -> HeaderSuffix {
    let reviewed_files = draft.reviewed_files().clone();
    let queue_window = cx.weak_entity();
    Rc::new(move |file, cx| {
        reviewed_checkbox(
            file.path().clone(),
            reviewed_files.contains(file.path()),
            editable,
            queue_window.clone(),
            cx,
        )
        .into_any_element()
    })
}

fn reviewed_checkbox(
    path: SharedString,
    reviewed: bool,
    editable: bool,
    queue_window: WeakEntity<QueueWindow>,
    cx: &App,
) -> impl IntoElement + use<> {
    Checkbox::new("file-reviewed")
        .accessibility_label(SharedString::from(format!("Reviewed {path}")))
        .tooltip("Reviewed")
        .checked(reviewed)
        .disabled(!editable)
        .xsmall()
        .items_center()
        .gap_1p5()
        .mr(HEADER_SUFFIX_TRAILING_MARGIN)
        .child(
            div().id("file-reviewed-label").test_support().child(
                Icon::new(IconName::Eye)
                    .xsmall()
                    .text_color(cx.theme().muted_foreground),
            ),
        )
        .on_click(move |reviewed, _, cx| {
            queue_window
                .update(cx, |queue_window, cx| {
                    queue_window.mark_file_reviewed(path.clone(), *reviewed, cx)
                })
                .ok();
        })
}

fn start_comment_button(
    marker: &DiffGutterMarker,
    line_selection_gestures: Entity<LineSelectionGestures>,
    cx: &App,
) -> impl IntoElement + use<> {
    let line = marker.position().clone();
    gutter_button(START_COMMENT, marker, cx)
        .test_support()
        .opacity(0.)
        .group_hover(obelus_diff::LINE_HOVER_GROUP, |button| button.opacity(1.))
        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
            cx.stop_propagation();
            let extending = event.modifiers.shift;
            line_selection_gestures.update(cx, |line_selection_gestures, cx| {
                line_selection_gestures.drag_from_start_comment(&line, extending, cx)
            });
        })
}

fn comment_on_line_selection_button(
    marker: &DiffGutterMarker,
    line_selection_gestures: Entity<LineSelectionGestures>,
    focus: &FocusHandle,
    cx: &App,
) -> impl IntoElement + use<> {
    let ring = cx.theme().ring;
    gutter_button(COMMENT_ON_LINE_SELECTION, marker, cx)
        .test_support()
        .track_focus(focus)
        .focus(move |button| button.border_2().border_color(ring))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, _, cx| {
            line_selection_gestures
                .update(cx, LineSelectionGestures::finish_keyboard_line_selection)
        })
}

fn gutter_button(id: &'static str, marker: &DiffGutterMarker, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(marker.label().clone())
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius)
        .bg(theme.primary)
        .text_color(theme.primary_foreground)
        .cursor_pointer()
        .child(Icon::new(IconName::Plus).xsmall())
}

fn comment_on_lines_label(lines: &DiffLineRange) -> SharedString {
    let side = match lines.end_side() {
        DiffSide::Original => "old",
        DiffSide::Modified => "new",
    };
    let (first, last) = (
        lines.start().min(lines.end()),
        lines.start().max(lines.end()),
    );
    if first == last {
        SharedString::from(format!("Comment on {side} line {last}"))
    } else {
        SharedString::from(format!("Comment on {side} lines {first} to {last}"))
    }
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

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;
    use gpui_kit::component::ThemeMode;

    use gpui_kit::Hsla;

    use super::*;
    use crate::theme;
    use crate::ui::find_query::MatchCase;

    const PATCH: &str = "diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1,2 +1,3 @@\n-old\n+new one\n+new two\n new three\n";

    fn found(cx: &mut App) -> ReviewDiff {
        let files = DiffFile::parse(PATCH).expect("the patch parses");
        let mut review = ReviewDiff::new(
            files,
            DiffMode::Unified,
            ShownLines::AroundChanges,
            &ReviewedFiles::default(),
            cx,
        );
        review.find(&FindQuery::new("new", MatchCase::Ignore), cx);
        review
    }

    fn current_at(current: usize, total: usize, cx: &App) -> Vec<Option<Hsla>> {
        let colors = MatchColors::of(cx.theme());
        (0..total)
            .map(|index| Some(colors.background(index == current)))
            .collect()
    }

    fn start(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            obelus_diff::init(cx);
            theme::change_mode(ThemeMode::Light, cx);
        });
    }

    #[gpui_kit::test]
    fn finding_highlights_every_match_with_the_first_current(cx: &mut TestAppContext) {
        start(cx);
        cx.update(|cx| {
            let review = found(cx);
            let total = review.match_count().expect("matches are found").total;

            assert!(total > 1);
            assert_eq!(review.match_backgrounds(), current_at(0, total, cx));
        });
    }

    #[gpui_kit::test]
    fn stepping_moves_the_current_highlight_with_it(cx: &mut TestAppContext) {
        start(cx);
        cx.update(|cx| {
            let mut review = found(cx);
            let total = review.match_count().expect("matches are found").total;

            review.step(StepDirection::Previous, cx);

            assert_eq!(review.match_backgrounds(), current_at(total - 1, total, cx));
        });
    }

    #[gpui_kit::test]
    fn recoloring_after_a_theme_change_highlights_in_the_new_colours(cx: &mut TestAppContext) {
        start(cx);
        cx.update(|cx| {
            let mut review = found(cx);
            review.step(StepDirection::Next, cx);
            let light = review.match_backgrounds();

            theme::change_mode(ThemeMode::Dark, cx);
            review.recolor(cx);

            let total = review.match_count().expect("matches are found").total;
            assert_ne!(review.match_backgrounds(), light);
            assert_eq!(review.match_backgrounds(), current_at(1, total, cx));
        });
    }

    #[gpui_kit::test]
    fn clearing_drops_every_highlight(cx: &mut TestAppContext) {
        start(cx);
        cx.update(|cx| {
            let mut review = found(cx);

            review.clear_matches(cx);

            assert!(review.match_backgrounds().is_empty());
        });
    }
}
