use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonGroup, ButtonVariants};
use gpui_kit::component::diff::{
    Diff, DiffAnnotation, DiffEvent, DiffFile, DiffHoverHighlight, DiffLineRange, DiffMode,
    DiffState,
};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::{ActiveTheme, Disableable, Selectable, Sizable};
use gpui_kit::{
    AnyElement, App, AppContext, ClickEvent, Context, ElementId, Entity, IntoElement,
    ParentElement, Role, SharedString, Styled, Subscription, TestSupportExt, Window, div,
    prelude::*,
};

use obelus_protocol::Decision;

use crate::ui::QueueWindow;
use crate::ui::annotation::{LineAnchor, recorded_location};
use crate::ui::content::OpenDecision;
use crate::ui::decision_bar::DecisionDraft;
use crate::ui::recorded_decision::recorded_annotation;

pub struct ReviewDiff {
    state: Entity<DiffState>,
    _selection_kept_on_one_side: Subscription,
}

impl ReviewDiff {
    pub fn new(files: Vec<DiffFile>, mode: DiffMode, cx: &mut App) -> Self {
        let state = cx.new(|cx| DiffState::new(files, cx).with_mode(mode));
        let selection_kept_on_one_side = cx.subscribe(&state, |state, event, cx| {
            if let DiffEvent::SelectionChanged(Some(range)) = event
                && range.side() != range.end_side()
            {
                let restarted_on_the_end_side = DiffLineRange::new(
                    range.path().clone(),
                    range.end_side(),
                    range.end(),
                    range.end(),
                );
                state.update(cx, |state, cx| {
                    state.set_selected_lines(Some(restarted_on_the_end_side), cx)
                });
            }
        });
        Self {
            state,
            _selection_kept_on_one_side: selection_kept_on_one_side,
        }
    }

    pub fn state(&self) -> &Entity<DiffState> {
        &self.state
    }

    pub fn show_as(&self, mode: DiffMode, cx: &mut App) {
        self.state.update(cx, |state, cx| state.set_mode(mode, cx));
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

struct AnnotationCard {
    description: SharedString,
    comment: Entity<TextareaState>,
    remove: ClickHandler,
}

pub fn diff(
    review: &ReviewDiff,
    mode: DiffMode,
    decision: Option<&OpenDecision>,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(mode_bar(mode, cx))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .child(annotated_diff(review, decision, cx)),
        )
        .into_any_element()
}

fn mode_bar(shown: DiffMode, cx: &Context<QueueWindow>) -> impl IntoElement + use<> {
    let mode_button = |id: &'static str, label: &'static str, mode: DiffMode| {
        Button::new(id)
            .label(label)
            .selected(shown == mode)
            .on_click(cx.listener(move |queue_window, _: &ClickEvent, _, cx| {
                queue_window.show_diffs_as(mode, cx)
            }))
    };
    div()
        .flex()
        .justify_end()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(
            ButtonGroup::new("diff-mode")
                .outline()
                .xsmall()
                .child(mode_button("unified-diff", "Unified", DiffMode::Unified))
                .child(mode_button("split-diff", "Split", DiffMode::Split)),
        )
}

fn annotated_diff(
    review: &ReviewDiff,
    decision: Option<&OpenDecision>,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    match decision {
        Some(OpenDecision::Drafting(draft)) => drafted_diff(review, draft, cx),
        Some(OpenDecision::Decided(decision)) => recorded_diff(review, decision, cx),
        None => Diff::new(&review.state).size_full().into_any_element(),
    }
}

fn recorded_diff(review: &ReviewDiff, decision: &Decision, cx: &App) -> AnyElement {
    let files = review.state.read(cx).files();
    let mut placed = Vec::new();
    let mut unplaced = Vec::new();
    for (index, annotation) in decision.ruling.annotations.iter().enumerate() {
        let id = ElementId::from(("recorded-annotation", index));
        match LineAnchor::of_recorded(annotation, files) {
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
        .map(|(id, anchor, comment)| (id, (anchor.description(), comment)))
        .collect();
    let diff = Diff::new(&review.state)
        .size_full()
        .annotations(annotations)
        .render_annotation(move |annotation, _, cx| match cards.get(annotation.id()) {
            Some((description, comment)) => {
                recorded_annotation(annotation.id().clone(), description.clone(), comment, cx)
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
                            .child("Comments on files this diff does not show"),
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
    let diff = Diff::new(&review.state).size_full();
    let editable = draft.is_editable();
    let cards: Rc<HashMap<ElementId, AnnotationCard>> = Rc::new(
        draft
            .annotations()
            .iter()
            .map(|annotation| {
                (
                    annotation.id.clone(),
                    AnnotationCard {
                        description: annotation.anchor.description(),
                        comment: annotation.comment.clone(),
                        remove: remove_listener(annotation.id.clone(), cx),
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
    .when(editable, |diff| {
        diff.hover_highlight(DiffHoverHighlight::LineNumber)
    })
    .into_any_element()
}

fn remove_listener(id: ElementId, cx: &Context<QueueWindow>) -> ClickHandler {
    Rc::new(cx.listener(move |queue_window, _: &ClickEvent, _, cx| {
        queue_window.remove_annotation(&id, cx)
    }))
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
    let remove = card.remove.clone();
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(card.description.clone()),
                )
                .child(
                    Button::new("remove-annotation")
                        .label("Remove")
                        .ghost()
                        .xsmall()
                        .disabled(!editable)
                        .on_click(move |event, window, cx| remove(event, window, cx)),
                ),
        )
        .child(
            div().id("annotation-comment").test_support().child(
                Textarea::new(&card.comment)
                    .aria_label(card.description.clone())
                    .disabled(!editable),
            ),
        )
        .into_any_element()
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
