use gpui_kit::base::{GlobalState, ObservedElement, TextSelection};
use gpui_kit::{
    Context, Div, ElementId, InteractiveElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    Pixels, Stateful, Styled, TestSupportExt, TitlebarOptions, Window, div, point, px,
};

use crate::ui::QueueWindow;

const WINDOW_TITLE: &str = "Obelus";
const TRAFFIC_LIGHT_SIZE: f32 = 14.;
const TRAFFIC_LIGHTS_LEFT: f32 = 14.;
const TITLE_BAR_ROW_HEIGHT_PX: f32 = 52.;
const TRAFFIC_LIGHTS_TOP: f32 = (TITLE_BAR_ROW_HEIGHT_PX - TRAFFIC_LIGHT_SIZE) / 2.;
const ROW_LEADING: Pixels = px(12.);

pub(crate) const SIDEBAR_TITLE_BAR_ID: &str = "sidebar-title-bar";
pub(crate) const CONTENT_TITLE_BAR_ID: &str = "content-title-bar";
pub(super) const TRAFFIC_LIGHTS_CLEARANCE: Pixels = px(80.);
pub(super) const TITLE_BAR_ROW_HEIGHT: Pixels = px(TITLE_BAR_ROW_HEIGHT_PX);

pub fn unified_title_bar() -> TitlebarOptions {
    TitlebarOptions {
        title: Some(WINDOW_TITLE.into()),
        appears_transparent: true,
        traffic_light_position: Some(point(px(TRAFFIC_LIGHTS_LEFT), px(TRAFFIC_LIGHTS_TOP))),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrafficLights {
    OverThisRow,
    Elsewhere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TitleBarRows {
    pub sidebar: TrafficLights,
    pub content: TrafficLights,
}

impl TitleBarRows {
    pub fn placed(sidebar_hidden: bool, window: &Window) -> Self {
        let over_the_leading_row = |leads: bool| {
            if leads && !window.is_fullscreen() {
                TrafficLights::OverThisRow
            } else {
                TrafficLights::Elsewhere
            }
        };
        Self {
            sidebar: over_the_leading_row(!sidebar_hidden),
            content: over_the_leading_row(sidebar_hidden),
        }
    }
}

impl TrafficLights {
    fn leading(self) -> Pixels {
        match self {
            Self::OverThisRow => TRAFFIC_LIGHTS_CLEARANCE,
            Self::Elsewhere => ROW_LEADING,
        }
    }
}

#[derive(Debug, Default)]
pub struct TitleBarPress {
    may_move_window: bool,
}

pub fn title_bar_row(
    id: impl Into<ElementId>,
    traffic_lights: TrafficLights,
    cx: &Context<QueueWindow>,
) -> ObservedElement<Stateful<Div>> {
    div()
        .id(id)
        .test_support()
        .flex_shrink_0()
        .h(TITLE_BAR_ROW_HEIGHT)
        .flex()
        .items_center()
        .pl(traffic_lights.leading())
        .pr(ROW_LEADING)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, window, cx| {
                let press = this.title_bar_press();
                press.may_move_window = false;
                if window.default_prevented() {
                    return;
                }
                GlobalState::suppress_text_selection(cx);
                if event.click_count == 2 {
                    window.titlebar_double_click();
                } else {
                    press.may_move_window = true;
                }
            }),
        )
        .on_mouse_down_out(cx.listener(|this, _, _, _| {
            this.title_bar_press().may_move_window = false;
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _, _, _| this.title_bar_press().may_move_window = false),
        )
        .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
            let may_move_window = std::mem::take(&mut this.title_bar_press().may_move_window);
            if !may_move_window || event.pressed_button != Some(MouseButton::Left) {
                return;
            }
            TextSelection::end(window, cx);
            cx.stop_active_drag(window);
            window.start_window_move();
        }))
}
