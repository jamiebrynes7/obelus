use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, Bounds, Div, Hsla, IntoElement, ParentElement, PathBuilder, Pixels, Role,
    Styled, TestSupportExt, Window, canvas, div, point, prelude::*, px,
};

const HEADLINE: &str = "Nothing to review";
const SUBLINE: &str = "Sessions appear as agents file them";

const BADGE_SIZE: Pixels = px(96.);
const TICK_WIDTH_OF_BADGE: f32 = 0.073;
const TICK_POINTS_OF_BADGE: [(f32, f32); 3] = [(0.28, 0.52), (0.44, 0.68), (0.73, 0.34)];

pub fn nothing_to_review(cx: &App) -> AnyElement {
    let theme = cx.theme();
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .id("nothing-to-review")
                .role(Role::Status)
                .test_support()
                .aria_label(format!("{HEADLINE}. {SUBLINE}"))
                .flex()
                .flex_col()
                .items_center()
                .child(nothing_to_review_badge(cx))
                .child(div().mt_4().text_lg().child(HEADLINE))
                .child(
                    div()
                        .mt_1()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(SUBLINE),
                ),
        )
        .into_any_element()
}

fn nothing_to_review_badge(cx: &App) -> Div {
    let theme = cx.theme();
    let tick = theme.background;
    div()
        .size(BADGE_SIZE)
        .rounded_full()
        .bg(theme.success)
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, (), window, _| paint_tick(bounds, tick, window),
            )
            .size_full(),
        )
}

fn paint_tick(bounds: Bounds<Pixels>, colour: Hsla, window: &mut Window) {
    let mut path = PathBuilder::stroke(bounds.size.width * TICK_WIDTH_OF_BADGE);
    let [start, rest @ ..] = TICK_POINTS_OF_BADGE
        .map(|(x, y)| bounds.origin + point(bounds.size.width * x, bounds.size.height * y));
    path.move_to(start);
    for to in rest {
        path.line_to(to);
    }
    match path.build() {
        Ok(path) => window.paint_path(path, colour),
        Err(error) => tracing::warn!(%error, "failed to build the nothing-to-review tick"),
    }
}
