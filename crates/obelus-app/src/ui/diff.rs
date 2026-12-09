use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonGroup};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::diff::{
    Diff, DiffAnnotation, DiffChangeIndicator, DiffEvent, DiffFile, DiffGutterMarker,
    DiffHoverHighlight, DiffLinePosition, DiffLineRange, DiffMode, DiffSide, DiffSpanHighlight,
    DiffState,
};
use gpui_kit::component::tree::{TreeItem, TreeState};
use gpui_kit::component::{ActiveTheme, Disableable, Icon, Selectable, Sizable};
use gpui_kit::{
    AnyElement, App, AppContext, ClickEvent, Context, ElementId, Entity, IntoElement, MouseButton,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Role, SharedString, Styled, Subscription,
    TestSupportExt, WeakEntity, Window, div, prelude::*, px,
};

use obelus_protocol::{Decision, SessionSummary};

use crate::ui::QueueWindow;
use crate::ui::annotation::{LineAnchor, recorded_location};
use crate::ui::annotation_card::AnnotationCard;
use crate::ui::content::OpenDecision;
use crate::ui::decision_draft::DecisionDraft;
use crate::ui::file_change::FileChanges;
use crate::ui::file_filter::{FileFilterField, every_file_tree_item};
use crate::ui::file_header::{HeaderSuffix, file_header};
use crate::ui::file_tree_items::files_in_tree_order;
use crate::ui::find_query::FindQuery;
use crate::ui::line_number_selection::LineNumberSelection;
use crate::ui::marker_selection::MarkerSelection;
use crate::ui::matches::{Findable, MatchColors, MatchCount, Matches};
use crate::ui::recorded_decision::recorded_annotation;
use crate::ui::reviewed_files::ReviewedFiles;
use crate::ui::step_direction::StepDirection;

const HEADER_SUFFIX_TRAILING_MARGIN: Pixels = px(8.);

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
    file_tree: Entity<TreeState>,
    file_paths: Rc<[SharedString]>,
    file_filter: Option<FileFilterField>,
    file_changes: Rc<FileChanges>,
    marker_selection: MarkerSelection,
    line_number_selection: LineNumberSelection,
    matches: Matches<DiffMatch>,
    _diff_follows_the_selected_file: Subscription,
}

struct DiffMatch {
    line: DiffLinePosition,
    range: Range<usize>,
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
        let (files, tree_items) = in_tree_order(files, &file_changes);
        let file_paths: Rc<[SharedString]> = files.iter().map(DiffFile::path).cloned().collect();
        let file_tree = cx.new(|cx| TreeState::new(cx).items(tree_items));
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
        let diff_follows_the_selected_file = diff_follows_the_selected_file(&file_tree, &state, cx);
        Self {
            state,
            file_tree,
            file_paths,
            file_filter: None,
            file_changes,
            marker_selection: MarkerSelection::default(),
            line_number_selection: LineNumberSelection::default(),
            matches: Matches::default(),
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
            let field = FileFilterField::new(
                &self.file_tree,
                self.file_paths.clone(),
                self.file_changes.clone(),
                window,
                cx,
            );
            self.file_filter = Some(field);
        }
    }

    pub fn file_changes(&self) -> &Rc<FileChanges> {
        &self.file_changes
    }

    fn view(&self, header_suffix: Option<HeaderSuffix>, cx: &App) -> Diff {
        let state = self.state.clone();
        Diff::new(&self.state)
            .size_full()
            .render_header(move |file, _, cx| file_header(file, &state, header_suffix.as_ref(), cx))
            .change_indicator(DiffChangeIndicator::None)
            .span_highlights(self.match_highlights(cx))
    }

    fn match_highlights(&self, cx: &App) -> Vec<DiffSpanHighlight> {
        let colors = MatchColors::of(cx.theme());
        self.matches
            .iter()
            .enumerate()
            .map(|(index, found)| {
                DiffSpanHighlight::new(found.line.clone(), found.range.clone())
                    .with_background(colors.background(self.matches.is_current(index)))
            })
            .collect()
    }

    fn reveal_current_match(&self, cx: &mut App) {
        if let Some(current) = self.matches.current() {
            let line = current.line.clone();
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
        if self.anchor_of(&selected, cx).is_some() {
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
            && self.anchor_of(selected, cx).is_none()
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
        LineAnchor::of(lines, file).filter(|anchor| self.carries_every_line_of(anchor, cx))
    }

    fn carries_every_line_of(&self, anchor: &LineAnchor, cx: &App) -> bool {
        let diff = self.state.read(cx);
        anchor.every_line().all(|line| diff.has_line(&line))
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
                    .map(move |range| DiffMatch {
                        line: line.clone(),
                        range,
                    })
            })
            .collect();
        self.matches = Matches::new(matches);
        self.reveal_current_match(cx);
    }

    fn step(&mut self, direction: StepDirection, cx: &mut App) {
        self.matches.step(direction);
        self.reveal_current_match(cx);
    }

    fn clear_matches(&mut self, _: &mut App) {
        self.matches = Matches::default();
    }

    fn match_count(&self) -> Option<MatchCount> {
        self.matches.count()
    }
}

fn in_tree_order(
    mut files: Vec<DiffFile>,
    changes: &FileChanges,
) -> (Vec<DiffFile>, Vec<TreeItem>) {
    let patch_order_paths: Vec<SharedString> = files.iter().map(DiffFile::path).cloned().collect();
    let tree_items = every_file_tree_item(&patch_order_paths, changes);
    let position_in_tree: HashMap<&SharedString, usize> = files_in_tree_order(&tree_items)
        .into_iter()
        .enumerate()
        .map(|(position, path)| (path, position))
        .collect();
    files.sort_by_key(|file| {
        position_in_tree
            .get(file.path())
            .map_or(usize::MAX, |position| *position)
    });
    (files, tree_items)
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
        None => review.view(None, cx).into_any_element(),
    }
}

fn recorded_diff(review: &ReviewDiff, decision: &Decision, cx: &App) -> AnyElement {
    let files = review.state.read(cx).files();
    let mut placed = Vec::new();
    let mut unplaced = Vec::new();
    for (index, annotation) in decision.ruling.annotations.iter().enumerate() {
        let id = ElementId::from(("recorded-annotation", index));
        match LineAnchor::of_recorded(annotation, files)
            .filter(|anchor| review.carries_every_line_of(anchor, cx))
        {
            Some(anchor) => placed.push((id, anchor, annotation.comment.clone())),
            None => unplaced.push(recorded_annotation(
                id,
                Some(recorded_location(annotation)),
                &annotation.comment,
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
        .view(None, cx)
        .annotations(annotations)
        .render_annotation(move |annotation, _, cx| match cards.get(annotation.id()) {
            Some((location, comment)) => {
                recorded_annotation(annotation.id().clone(), Some(location.clone()), comment, cx)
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
    let editable = draft.is_editable();
    let diff = review.view(Some(reviewed_checkbox_suffix(draft, editable, cx)), cx);
    let cards: Rc<HashMap<ElementId, AnnotationCard>> = Rc::new(
        draft
            .annotations()
            .iter()
            .filter_map(|annotation| {
                let location = annotation.anchor.on_diff()?.location();
                let card = AnnotationCard::of(annotation, Some(location), cx);
                Some((annotation.id.clone(), card))
            })
            .collect(),
    );
    diff.annotations(draft.annotations().iter().filter_map(|annotation| {
        let lines = annotation.anchor.on_diff()?;
        Some(DiffAnnotation::line(
            annotation.id.clone(),
            lines.last_line().clone(),
        ))
    }))
    .render_annotation(move |annotation, _, cx| match cards.get(annotation.id()) {
        Some(card) => card.render(editable, cx),
        None => div().into_any_element(),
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
