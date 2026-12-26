use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::text::{TextView, TextViewStyle};
use gpui_kit::component::{ActiveTheme, Icon, Sizable};
use gpui_kit::{
    AnyElement, ClickEvent, Context, FontWeight, IntoElement, ParentElement, Role, SharedString,
    Styled, TestSupportExt, div, prelude::*, relative,
};

use crate::content::markdown_as_plain_text;
use crate::ui::QueueWindow;

const SHARE_OF_THE_PANE_AT_MOST: f32 = 0.4;

fn headings_near_body_size() -> TextViewStyle {
    TextViewStyle::default().heading_font_size(|level, base| {
        base * match level {
            1 => 1.25,
            2 => 1.125,
            _ => 1.,
        }
    })
}

pub struct ReviewDescription {
    markdown: SharedString,
    accessible_name: SharedString,
    collapsed: bool,
}

impl ReviewDescription {
    pub fn expanded(markdown: String) -> Self {
        let accessible_name = markdown_as_plain_text(&markdown);
        Self {
            markdown: markdown.into(),
            accessible_name: accessible_name.into(),
            collapsed: false,
        }
    }

    pub fn markdown(&self) -> &SharedString {
        &self.markdown
    }

    pub fn accessible_name(&self) -> &SharedString {
        &self.accessible_name
    }

    pub fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    pub fn toggle(&mut self) {
        self.collapsed = !self.collapsed;
    }

    pub fn render(&self, cx: &Context<QueueWindow>) -> AnyElement {
        let theme = cx.theme();
        let (icon, action) = if self.is_collapsed() {
            (IconName::ChevronRight, "Show description")
        } else {
            (IconName::ChevronDown, "Hide description")
        };
        div()
            .id("review-description")
            .role(Role::Region)
            .test_support()
            .aria_label("Description")
            .flex_shrink_0()
            .max_h(relative(SHARE_OF_THE_PANE_AT_MOST))
            .flex()
            .flex_col()
            .border_b_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_3()
                    .px_3()
                    .py_1()
                    .min_h_0()
                    .child(
                        Button::new("toggle-review-description")
                            .small()
                            .ghost()
                            .icon(Icon::new(icon))
                            .tooltip(action)
                            .accessibility_label(action)
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.toggle_review_description(cx);
                            })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .id("review-description-header")
                                    .test_support()
                                    .h_6()
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.toggle_review_description(cx);
                                    }))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.muted_foreground)
                                    .child("Description"),
                            )
                            .when(!self.is_collapsed(), |column| {
                                column.child(
                                    div()
                                        .id("review-description-text")
                                        .test_support()
                                        .aria_label(self.accessible_name().clone())
                                        .flex_1()
                                        .min_h_0()
                                        .overflow_y_scroll()
                                        .pt_2()
                                        .pb_2()
                                        .text_sm()
                                        .child(
                                            TextView::markdown(
                                                "review-description-markdown",
                                                self.markdown().clone(),
                                            )
                                            .style(headings_near_body_size()),
                                        ),
                                )
                            }),
                    ),
            )
            .into_any_element()
    }
}
