mod app_kit;
#[cfg(test)]
pub mod recorded_dock;

use gpui_kit::{App, Entity, Subscription};

use crate::queue::SessionQueue;

pub use app_kit::AppKitDock;

pub trait DockBadge: 'static {
    fn set_badge_label(&mut self, label: Option<&str>);
}

pub fn badge_label(pending: usize) -> Option<String> {
    (pending > 0).then(|| pending.to_string())
}

pub fn follow_pending_count(
    queue: &Entity<SessionQueue>,
    mut dock: impl DockBadge,
    cx: &mut App,
) -> Subscription {
    let mut shown = badge_label(queue.read(cx).pending_count());
    dock.set_badge_label(shown.as_deref());
    cx.observe(queue, move |queue, cx| {
        let label = badge_label(queue.read(cx).pending_count());
        if label != shown {
            dock.set_badge_label(label.as_deref());
            shown = label;
        }
    })
}

#[cfg(test)]
mod tests {
    use gpui_kit::{AppContext, TestAppContext};
    use obelus_protocol::SessionSummary;
    use obelus_protocol::test_support::{annotate_filing, summary};

    use super::recorded_dock::{RecordedDock, badges};
    use super::*;

    fn session(id: &str) -> SessionSummary {
        summary(
            id,
            "2026-11-29T10:00:00Z",
            annotate_filing(&format!("Title of {id}"), "/a"),
        )
    }

    #[test]
    fn an_empty_queue_has_no_badge() {
        assert_eq!(badge_label(0), None);
    }

    #[test]
    fn a_pending_queue_badges_its_count() {
        assert_eq!(badge_label(1).as_deref(), Some("1"));
        assert_eq!(badge_label(12).as_deref(), Some("12"));
    }

    #[gpui_kit::test]
    fn following_starts_by_showing_the_current_count(cx: &mut TestAppContext) {
        let queue = cx.new(|_| {
            let mut queue = SessionQueue::default();
            queue.replace([session("ob-aaaaa1"), session("ob-bbbbb1")]);
            queue
        });
        let dock = RecordedDock::default();

        let _following = cx.update(|cx| follow_pending_count(&queue, dock.clone(), cx));

        assert_eq!(dock.shown(), badges(&[Some("2")]));
    }
}
