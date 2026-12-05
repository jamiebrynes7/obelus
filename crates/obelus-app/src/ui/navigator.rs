use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::resizable::{HandleEdge, resize_handle};
use gpui_kit::component::{ActiveTheme, Icon, Sizable};
use gpui_kit::{
    AnyElement, Axis, ClickEvent, Context, DragMoveEvent, Empty, FontWeight, IntoElement,
    ParentElement, Pixels, Render, Styled, TestSupportExt, Window, div, prelude::*, px,
};

use crate::ui::QueueWindow;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NavigatorWidth(Pixels);

impl NavigatorWidth {
    pub const NARROWEST: Self = Self(px(160.));
    pub const WIDEST: Self = Self(px(480.));

    pub fn clamped(width: Pixels) -> Self {
        Self(width.clamp(Self::NARROWEST.0, Self::WIDEST.0))
    }

    pub fn pixels(self) -> Pixels {
        self.0
    }
}

impl Default for NavigatorWidth {
    fn default() -> Self {
        Self(px(240.))
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct NavigatorColumn {
    pub hidden: bool,
    pub width: NavigatorWidth,
}

pub struct Navigator {
    pub id: &'static str,
    pub title: &'static str,
    pub icon: IconName,
    pub hide: NavigatorToggle,
    pub show: NavigatorToggle,
}

pub struct NavigatorToggle {
    pub id: &'static str,
    pub action: &'static str,
}

#[derive(Clone)]
struct NavigatorEdgeDrag;

impl Render for NavigatorEdgeDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

impl Navigator {
    pub fn render(
        &self,
        column: NavigatorColumn,
        summary: Option<AnyElement>,
        body: impl IntoIterator<Item = AnyElement>,
        cx: &Context<QueueWindow>,
    ) -> AnyElement {
        if column.hidden {
            return self.hidden(cx);
        }
        let theme = cx.theme();
        div()
            .id(self.id)
            .test_support()
            .relative()
            .w(column.width.pixels())
            .min_w(NavigatorWidth::NARROWEST.pixels())
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .border_r_1()
            .border_color(theme.border)
            .on_drag_move(
                cx.listener(|this, event: &DragMoveEvent<NavigatorEdgeDrag>, _, cx| {
                    let width = event.event.position.x - event.bounds.left();
                    this.resize_navigator(NavigatorWidth::clamped(width), cx);
                }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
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
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(self.title))
                            .children(summary),
                    )
                    .child(navigator_toggle(&self.hide, IconName::ChevronsLeft, cx)),
            )
            .children(body)
            .child(
                resize_handle("navigator-edge", Axis::Horizontal)
                    .inside(HandleEdge::Trailing)
                    .on_drag(NavigatorEdgeDrag, |drag, _, _, cx| cx.new(|_| drag.clone())),
            )
            .into_any_element()
    }

    fn hidden(&self, cx: &Context<QueueWindow>) -> AnyElement {
        div()
            .id(self.id)
            .test_support()
            .h_full()
            .flex_shrink_0()
            .p_1()
            .border_r_1()
            .border_color(cx.theme().border)
            .child(navigator_toggle(&self.show, self.icon, cx))
            .into_any_element()
    }
}

fn navigator_toggle(toggle: &NavigatorToggle, icon: IconName, cx: &Context<QueueWindow>) -> Button {
    Button::new(toggle.id)
        .small()
        .ghost()
        .icon(Icon::new(icon))
        .tooltip(toggle.action)
        .accessibility_label(toggle.action)
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_navigator(cx)))
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    #[test]
    fn a_width_outside_the_bounds_is_clamped_to_the_nearest_bound() {
        assert_eq!(NavigatorWidth::clamped(px(300.)).pixels(), px(300.));
        assert_eq!(NavigatorWidth::clamped(px(40.)), NavigatorWidth::NARROWEST);
        assert_eq!(NavigatorWidth::clamped(px(900.)), NavigatorWidth::WIDEST);
    }
}
