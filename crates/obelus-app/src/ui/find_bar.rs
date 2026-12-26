use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{ActiveTheme, Icon, Selectable, Sizable};
use gpui_kit::{
    App, AppContext, ClickEvent, Context, Entity, InteractiveElement, IntoElement, KeyBinding,
    ParentElement, Role, SharedString, Styled, Subscription, TestSupportExt, Window, actions, div,
    prelude::*, px,
};

use crate::ui::QueueWindow;
use crate::ui::find_query::{FindQuery, MatchCase};
use crate::ui::line_ending::without_final_line_ending;
use crate::ui::matches::MatchCount;
use crate::ui::step_direction::StepDirection;
use crate::ui::window::QUEUE_WINDOW_CONTEXT;

actions!(find, [Find, FindNext, FindPrevious, CloseFind]);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-f", Find, Some(QUEUE_WINDOW_CONTEXT)),
        KeyBinding::new("cmd-g", FindNext, Some(QUEUE_WINDOW_CONTEXT)),
        KeyBinding::new("cmd-shift-g", FindPrevious, Some(QUEUE_WINDOW_CONTEXT)),
        KeyBinding::new("escape", CloseFind, Some(QUEUE_WINDOW_CONTEXT)),
    ]);
}

pub struct FindBar {
    input: Entity<InputState>,
    case: MatchCase,
    is_open: bool,
    _follows_its_input: Subscription,
}

impl FindBar {
    pub fn render(
        &self,
        found: Option<MatchCount>,
        cx: &Context<QueueWindow>,
    ) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let count = SharedString::from(MatchCount::label(found));
        div()
            .id("find-bar")
            .test_support()
            .flex()
            .items_center()
            .gap_1()
            .px_3()
            .py_1()
            .border_b_1()
            .border_color(theme.border)
            .child(div().flex_1())
            .child(
                div().w(px(280.)).child(
                    Input::new(&self.input)
                        .small()
                        .prefix(Icon::new(IconName::Search).xsmall())
                        .suffix(
                            Button::new("match-case")
                                .xsmall()
                                .ghost()
                                .icon(Icon::new(IconName::CaseSensitive))
                                .tooltip("Match case")
                                .accessibility_label("Match case")
                                .selected(self.case == MatchCase::Exact)
                                .on_click(cx.listener(|queue_window, _: &ClickEvent, _, cx| {
                                    queue_window.toggle_find_match_case(cx)
                                })),
                        )
                        .aria_label("Find"),
                ),
            )
            .children(self.has_query(cx).then(|| {
                div()
                    .id("find-count")
                    .role(Role::Status)
                    .test_support()
                    .aria_label(count.clone())
                    .px_2()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(count)
            }))
            .child(
                find_bar_button("find-previous", IconName::ChevronUp, "Previous match").on_click(
                    cx.listener(|queue_window, _: &ClickEvent, _, cx| {
                        queue_window.step_match(StepDirection::Previous, cx)
                    }),
                ),
            )
            .child(
                find_bar_button("find-next", IconName::ChevronDown, "Next match").on_click(
                    cx.listener(|queue_window, _: &ClickEvent, _, cx| {
                        queue_window.step_match(StepDirection::Next, cx)
                    }),
                ),
            )
            .child(
                find_bar_button("close-find", IconName::Close, "Close find").on_click(cx.listener(
                    |queue_window, _: &ClickEvent, window, cx| {
                        queue_window.dismiss_find(window, cx);
                    },
                )),
            )
    }

    pub fn new(window: &mut Window, cx: &mut Context<QueueWindow>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Find"));
        let follows_its_input = cx.subscribe_in(
            &input,
            window,
            |queue_window, _, event: &InputEvent, _, cx| match event {
                InputEvent::Change => queue_window.find_again(cx),
                InputEvent::PressEnter { shift, .. } => {
                    let direction = if *shift {
                        StepDirection::Previous
                    } else {
                        StepDirection::Next
                    };
                    queue_window.step_match(direction, cx)
                }
                InputEvent::Focus | InputEvent::Blur => {}
            },
        );
        Self {
            input,
            case: MatchCase::default(),
            is_open: false,
            _follows_its_input: follows_its_input,
        }
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn open(&mut self, prefill: Option<&str>, window: &mut Window, cx: &mut App) {
        self.is_open = true;
        self.input.update(cx, |input, cx| {
            if let Some(prefill) = prefill {
                input.replace_all(prefill.to_owned(), window, cx);
            }
            input.focus(window, cx);
            input.select_all(window, cx);
        });
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }

    pub fn toggle_match_case(&mut self) {
        self.case = match self.case {
            MatchCase::Ignore => MatchCase::Exact,
            MatchCase::Exact => MatchCase::Ignore,
        };
    }

    fn has_query(&self, cx: &App) -> bool {
        !self.input.read(cx).value().is_empty()
    }

    pub fn query(&self, cx: &App) -> FindQuery {
        FindQuery::new(&self.input.read(cx).value(), self.case)
    }
}

pub fn query_from_selection(selected_text: &str) -> Option<&str> {
    let line = without_final_line_ending(selected_text);
    let is_one_line = !line.contains(['\n', '\r']);
    (is_one_line && !line.trim().is_empty()).then_some(line)
}

fn find_bar_button(id: &'static str, icon: IconName, action: &'static str) -> Button {
    Button::new(id)
        .small()
        .ghost()
        .icon(Icon::new(icon))
        .tooltip(action)
        .accessibility_label(action)
}

#[cfg(test)]
mod tests {
    use super::query_from_selection;

    #[test]
    fn a_selection_within_a_line_is_the_query_as_selected() {
        assert_eq!(query_from_selection(" fn main"), Some(" fn main"));
    }

    #[test]
    fn a_whole_selected_line_is_the_query_without_its_line_ending() {
        assert_eq!(query_from_selection("new\n"), Some("new"));
        assert_eq!(query_from_selection("new\r\n"), Some("new"));
    }

    #[test]
    fn a_selection_across_lines_is_no_query() {
        assert_eq!(query_from_selection("old\nnew"), None);
        assert_eq!(query_from_selection("old\nnew\n"), None);
    }

    #[test]
    fn a_blank_selection_is_no_query() {
        assert_eq!(query_from_selection(""), None);
        assert_eq!(query_from_selection("  \n"), None);
    }
}
