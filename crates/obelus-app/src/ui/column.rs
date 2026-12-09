use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::{
    AnyElement, App, Div, FontWeight, ParentElement, Pixels, SharedString, Styled, div, px,
};

const COLUMN_HEADER_HEIGHT: Pixels = px(33.);

pub fn column_header(
    title: impl Into<SharedString>,
    summary: Option<AnyElement>,
    toggle: Option<Button>,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .min_h(COLUMN_HEADER_HEIGHT)
        .pl_3()
        .pr_1()
        .py_1()
        .border_b_1()
        .border_color(theme.border)
        .child(
            div()
                .flex()
                .items_baseline()
                .gap_2()
                .min_w_0()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(div().font_weight(FontWeight::SEMIBOLD).child(title.into()))
                .children(summary),
        )
        .children(toggle)
}
