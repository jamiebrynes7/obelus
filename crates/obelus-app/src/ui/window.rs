use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window, div,
};

use crate::daemon::Link;
use crate::queue::SessionQueue;
use crate::ui::sidebar;

pub struct QueueWindow {
    link: Entity<Link>,
    queue: Entity<SessionQueue>,
    _rerender_on_link_change: Subscription,
    _rerender_on_queue_change: Subscription,
}

impl QueueWindow {
    pub fn new(link: Entity<Link>, queue: Entity<SessionQueue>, cx: &mut Context<Self>) -> Self {
        let rerender_on_link_change = cx.observe(&link, |_, _, cx| cx.notify());
        let rerender_on_queue_change = cx.observe(&queue, |_, _, cx| cx.notify());
        Self {
            link,
            queue,
            _rerender_on_link_change: rerender_on_link_change,
            _rerender_on_queue_change: rerender_on_queue_change,
        }
    }
}

impl Render for QueueWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar = sidebar::sidebar(self.link.read(cx).connection(), self.queue.read(cx), cx);
        let theme = cx.theme();
        div()
            .size_full()
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(sidebar)
            .child(div().flex_1())
    }
}
