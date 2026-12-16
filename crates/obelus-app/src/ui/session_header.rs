use std::path::Path;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants, DropdownButton};
use gpui_kit::component::input::Textarea;
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::{ActiveTheme, Disableable, Icon, Selectable, Sizable};
use gpui_kit::{
    AnyElement, ClickEvent, Context, FontWeight, IntoElement, ParentElement, Role, SharedString,
    Styled, TestSupportExt, div, prelude::*,
};
use obelus_diff::DiffMode;
use obelus_protocol::{SessionSummary, Verdict, display_path};

use crate::ui::QueueWindow;
use crate::ui::content::OpenDecision;
use crate::ui::decision_draft::{DecisionDraft, Submission};
use crate::ui::diff;
use crate::ui::recorded_decision::{recorded_comment, recorded_verdict};
use crate::ui::session_labels::kind_label;
use crate::ui::title_bar::{CONTENT_TITLE_BAR_ID, TrafficLights, title_bar_row};
use crate::ui::verdict::{
    solid_verdict_button_divider, verdict_action, verdict_button_has_status_variant,
    verdict_button_variant,
};

pub(crate) const VERDICTS_ID: &str = "verdicts";
pub(crate) const DECIDE_ID: &str = "decide";
pub(crate) const SESSION_TITLE_ID: &str = "session-title";

pub fn session_header(
    session: &SessionSummary,
    user_home: Option<&Path>,
    sidebar_toggle: Button,
    traffic_lights: TrafficLights,
    diff_mode: Option<DiffMode>,
    decision: Option<&OpenDecision>,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let theme = cx.theme();
    let (actions, details) = match decision {
        Some(OpenDecision::Drafting(draft)) => {
            (Some(decision_actions(draft, cx)), draft_details(draft, cx))
        }
        Some(OpenDecision::Decided(decision)) => (
            Some(recorded_verdict(decision, cx)),
            recorded_comment(decision),
        ),
        None => (None, None),
    };
    div()
        .id("session-header")
        .test_support()
        .flex()
        .flex_col()
        .border_b_1()
        .border_color(theme.border)
        .bg(theme.background)
        .child(
            title_bar_row(CONTENT_TITLE_BAR_ID, traffic_lights, cx)
                .justify_between()
                .gap_3()
                .child(sidebar_toggle)
                .child(identity(session, user_home, cx))
                .child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .gap_3()
                        .children(diff_mode.map(|_| diff::row_drawing_toggle(cx)))
                        .children(diff_mode.map(|shown| diff::mode_toggle(shown, cx)))
                        .children(actions),
                ),
        )
        .children(details.map(|details| div().px_3().pb_3().child(details)))
        .into_any_element()
}

pub fn header_without_summary(
    sidebar_toggle: Button,
    traffic_lights: TrafficLights,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    title_bar_row(CONTENT_TITLE_BAR_ID, traffic_lights, cx)
        .border_b_1()
        .border_color(cx.theme().border)
        .child(sidebar_toggle)
        .into_any_element()
}

fn identity(
    session: &SessionSummary,
    user_home: Option<&Path>,
    cx: &Context<QueueWindow>,
) -> impl IntoElement + use<> {
    let muted = cx.theme().muted_foreground;
    let filing = &session.metadata.filing;
    let title = SharedString::from(filing.title.as_str().to_owned());
    let group = SharedString::from(display_path(&filing.group, user_home));
    let kind = kind_label(&filing.subject);
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .id(SESSION_TITLE_ID)
                .test_support()
                .aria_label(title.clone())
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .flex()
                .gap_1()
                .min_w_0()
                .text_xs()
                .text_color(muted)
                .child(
                    div()
                        .id("session-group")
                        .test_support()
                        .aria_label(group.clone())
                        .min_w_0()
                        .truncate()
                        .child(group),
                )
                .child(div().flex_shrink_0().child("·"))
                .child(
                    div()
                        .id("session-kind")
                        .test_support()
                        .aria_label(kind)
                        .flex_shrink_0()
                        .child(kind),
                ),
        )
}

fn decision_actions(draft: &DecisionDraft, cx: &Context<QueueWindow>) -> AnyElement {
    div()
        .id("decision-actions")
        .test_support()
        .flex()
        .items_center()
        .gap_3()
        .child(comment_toggle(draft, cx))
        .child(verdict_menu(draft, cx))
        .into_any_element()
}

fn comment_toggle(draft: &DecisionDraft, cx: &Context<QueueWindow>) -> Button {
    let (icon, accessible) = if draft.has_overall_comment(cx) {
        (IconName::MessageSquareText, "Comment (written)")
    } else {
        (IconName::MessageSquare, "Comment")
    };
    Button::new("comment-toggle")
        .small()
        .ghost()
        .icon(Icon::new(icon))
        .tooltip("Overall comment")
        .accessibility_label(accessible)
        .selected(draft.is_overall_comment_revealed())
        .toggled(draft.is_overall_comment_revealed())
        .on_click(
            cx.listener(|this, _: &ClickEvent, window, cx| this.toggle_overall_comment(window, cx)),
        )
}

fn verdict_menu(draft: &DecisionDraft, cx: &Context<QueueWindow>) -> DropdownButton {
    let queue_window = cx.entity().downgrade();
    let staged = draft.staged_verdict();
    DropdownButton::new(VERDICTS_ID)
        .button(
            Button::new(DECIDE_ID)
                .px_3()
                .label(verdict_action(staged))
                .on_click(cx.listener(|this, _, window, cx| this.decide(window, cx))),
        )
        .with_variant(verdict_button_variant(staged))
        .small()
        .when(verdict_button_has_status_variant(staged), |split| split.gap_px())
        .when_some(solid_verdict_button_divider(staged, cx), |split, divider| {
            split.rounded(cx.theme().radius).bg(divider)
        })
        .disabled(!draft.is_editable())
        .menu_accessibility_label("Choose a verdict")
        .dropdown_menu(move |menu, _, _| {
            [Verdict::Approved, Verdict::ChangesRequested, Verdict::Dismissed]
                .into_iter()
                .fold(menu, |menu, verdict| {
                    let queue_window = queue_window.clone();
                    menu.item(
                        PopupMenuItem::new(verdict_action(verdict))
                            .checked(verdict == staged)
                            .on_click(move |_, _, cx| {
                                if let Err(error) = queue_window
                                    .update(cx, |this, cx| this.stage_verdict(verdict, cx))
                                {
                                    tracing::warn!(%error, "a verdict was staged after its window closed");
                                }
                            }),
                    )
                })
        })
}

fn draft_details(draft: &DecisionDraft, cx: &Context<QueueWindow>) -> Option<AnyElement> {
    let not_recorded = not_recorded(draft.submission(), cx);
    let comment = draft.is_overall_comment_revealed().then(|| {
        div().id("decision-comment").test_support().child(
            Textarea::new(draft.overall_comment())
                .aria_label("Overall comment")
                .disabled(!draft.is_editable()),
        )
    });
    if not_recorded.is_none() && comment.is_none() {
        return None;
    }
    Some(
        div()
            .flex()
            .flex_col()
            .gap_2()
            .children(not_recorded)
            .children(comment)
            .into_any_element(),
    )
}

fn not_recorded(submission: &Submission, cx: &Context<QueueWindow>) -> Option<AnyElement> {
    let Submission::NotRecorded { reason } = submission else {
        return None;
    };
    let reason = SharedString::from(reason.clone());
    Some(
        div()
            .id("decision-not-recorded")
            .role(Role::Alert)
            .test_support()
            .aria_label(reason.clone())
            .flex()
            .flex_col()
            .gap_1()
            .child(div().text_sm().child("The decision was not recorded."))
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(reason),
            )
            .into_any_element(),
    )
}
