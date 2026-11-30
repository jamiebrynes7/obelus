use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window,
    div,
};
use obelus_protocol::SessionId;

use crate::content::{OpenSession, SessionContent};
use crate::daemon::{Connection, Link};
use crate::queue::SessionQueue;
use crate::ui::shown_content::ShownContent;
use crate::ui::{content, sidebar};

pub struct QueueWindow {
    link: Entity<Link>,
    queue: Entity<SessionQueue>,
    open_session: OpenSession<ShownContent>,
    _rerender_on_link_change: Subscription,
    _rerender_on_queue_change: Subscription,
}

impl QueueWindow {
    pub fn new(link: Entity<Link>, queue: Entity<SessionQueue>, cx: &mut Context<Self>) -> Self {
        let rerender_on_link_change = cx.observe(&link, |this, link, cx| {
            if *link.read(cx).connection() == Connection::Connected {
                this.retry_unavailable_session(cx);
            }
            cx.notify();
        });
        let rerender_on_queue_change = cx.observe(&queue, |_, _, cx| cx.notify());
        Self {
            link,
            queue,
            open_session: OpenSession::default(),
            _rerender_on_link_change: rerender_on_link_change,
            _rerender_on_queue_change: rerender_on_queue_change,
        }
    }

    pub fn open(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if !self.open_session.open(id.clone()) {
            return;
        }
        cx.notify();
        let fetched = self.link.read(cx).fetch_session(id.clone());
        cx.spawn(async move |this, cx| {
            let loaded = match fetched.await {
                Ok(session) => Ok(cx
                    .background_spawn(async move { SessionContent::of(&session) })
                    .await),
                Err(error) => {
                    tracing::warn!(%id, %error, "failed to load a session");
                    Err(error.to_string())
                }
            };
            this.update(cx, |this, cx| {
                if !this.open_session.is_loading(&id) {
                    return;
                }
                let shown = loaded.map(|content| ShownContent::show(content, cx));
                this.open_session.resolve(&id, shown);
                cx.notify();
            })
        })
        .detach();
    }

    fn retry_unavailable_session(&mut self, cx: &mut Context<Self>) {
        if let OpenSession::Unavailable { id, .. } = &self.open_session {
            self.open(id.clone(), cx);
        }
    }
}

impl Render for QueueWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar = sidebar::sidebar(
            self.link.read(cx).connection(),
            self.queue.read(cx),
            self.open_session.open_id(),
            cx,
        );
        let content = content::content_pane(&self.open_session, cx);
        let theme = cx.theme();
        div()
            .size_full()
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(sidebar)
            .child(content)
    }
}

#[cfg(test)]
mod tests {
    use std::thread;
    use std::time::{Duration, Instant};

    use gpui_kit::{TestAppContext, WindowHandle};
    use obelus_client::Client;
    use obelus_protocol::test_support::annotate_session;
    use obelusd::test_support::TestDaemon;

    use super::*;

    const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
    const DEADLINE: Duration = Duration::from_secs(10);

    fn queue_window(daemon: &TestDaemon, cx: &mut TestAppContext) -> WindowHandle<QueueWindow> {
        cx.executor().allow_parking();
        cx.update(gpui_kit::init);
        let queue = cx.new(|_| SessionQueue::default());
        let link = cx
            .update(|cx| {
                Link::follow(
                    daemon.home().socket(),
                    RECONNECT_INTERVAL,
                    queue.clone(),
                    cx,
                )
            })
            .unwrap();
        cx.add_window(|_, cx| QueueWindow::new(link, queue, cx))
    }

    fn wait_for(
        cx: &mut TestAppContext,
        window: WindowHandle<QueueWindow>,
        what: &str,
        condition: impl Fn(&OpenSession<ShownContent>) -> bool,
    ) {
        let give_up_at = Instant::now() + DEADLINE;
        loop {
            cx.run_until_parked();
            let met = window
                .read_with(cx, |window, _| condition(&window.open_session))
                .unwrap();
            if met {
                return;
            }
            assert!(
                Instant::now() < give_up_at,
                "timed out waiting until {what}"
            );
            thread::sleep(RECONNECT_INTERVAL);
        }
    }

    #[gpui_kit::test]
    fn a_session_that_could_not_load_is_fetched_again_once_the_daemon_is_back(
        cx: &mut TestAppContext,
    ) {
        let mut daemon = TestDaemon::start();
        let id = Client::connect(&daemon.home().socket())
            .unwrap()
            .create(annotate_session("Spec", "/repo"))
            .unwrap();
        daemon.stop();
        let window = queue_window(&daemon, cx);

        window
            .update(cx, |window, _, cx| window.open(id.clone(), cx))
            .unwrap();
        wait_for(cx, window, "the session is unavailable", |open| {
            matches!(open, OpenSession::Unavailable { .. })
        });

        daemon.restart();

        wait_for(
            cx,
            window,
            "the session is fetched again",
            |open| match open {
                OpenSession::Showing { id: shown, .. } => *shown == id,
                OpenSession::Unavailable { reason, .. } => reason.contains("unknown session"),
                OpenSession::Nothing | OpenSession::Loading { .. } => false,
            },
        );
    }
}
