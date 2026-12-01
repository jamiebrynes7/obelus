use obelus_protocol::SessionId;

use crate::queue::SessionQueue;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct PendingOrder(Vec<SessionId>);

impl PendingOrder {
    pub fn of(queue: &SessionQueue) -> Self {
        Self(
            queue
                .pending_groups()
                .into_iter()
                .flat_map(|group| group.newest_first)
                .map(|session| session.metadata.id.clone())
                .collect(),
        )
    }

    pub fn contains(&self, id: &SessionId) -> bool {
        self.0.contains(id)
    }

    pub fn replacement_for(&self, departed: &SessionId, remaining: &Self) -> Option<&SessionId> {
        let position = self.0.iter().position(|id| id == departed)?;
        let (before, after) = self.0.split_at(position);
        after
            .iter()
            .skip(1)
            .chain(before.iter().rev())
            .find(|id| remaining.contains(id))
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::{annotate_filing, session_id, summary};

    use super::*;

    fn order(ids: &[&str]) -> PendingOrder {
        PendingOrder(ids.iter().map(|id| session_id(id)).collect())
    }

    #[test]
    fn follows_the_session_listed_after_the_one_that_left() {
        let before = order(&["ob-aaaaa1", "ob-bbbbb1", "ob-ccccc1"]);
        let remaining = order(&["ob-aaaaa1", "ob-ccccc1"]);

        assert_eq!(
            before.replacement_for(&session_id("ob-bbbbb1"), &remaining),
            Some(&session_id("ob-ccccc1"))
        );
    }

    #[test]
    fn skips_later_sessions_that_left_along_with_it() {
        let before = order(&["ob-aaaaa1", "ob-bbbbb1", "ob-ccccc1", "ob-ddddd1"]);
        let remaining = order(&["ob-aaaaa1", "ob-ddddd1"]);

        assert_eq!(
            before.replacement_for(&session_id("ob-bbbbb1"), &remaining),
            Some(&session_id("ob-ddddd1"))
        );
    }

    #[test]
    fn falls_back_to_the_nearest_earlier_session_when_the_last_one_left() {
        let before = order(&["ob-aaaaa1", "ob-bbbbb1", "ob-ccccc1"]);
        let remaining = order(&["ob-aaaaa1", "ob-bbbbb1"]);

        assert_eq!(
            before.replacement_for(&session_id("ob-ccccc1"), &remaining),
            Some(&session_id("ob-bbbbb1"))
        );
    }

    #[test]
    fn a_session_filed_since_is_not_a_replacement() {
        let before = order(&["ob-aaaaa1"]);
        let remaining = order(&["ob-zzzzz1"]);

        assert_eq!(
            before.replacement_for(&session_id("ob-aaaaa1"), &remaining),
            None
        );
    }

    #[test]
    fn has_no_replacement_once_nothing_is_pending() {
        let before = order(&["ob-aaaaa1", "ob-bbbbb1"]);

        assert_eq!(
            before.replacement_for(&session_id("ob-aaaaa1"), &PendingOrder::default()),
            None
        );
    }

    #[test]
    fn a_session_that_was_never_pending_has_no_replacement() {
        let before = order(&["ob-aaaaa1"]);
        let remaining = order(&["ob-aaaaa1"]);

        assert_eq!(
            before.replacement_for(&session_id("ob-bbbbb1"), &remaining),
            None
        );
    }

    #[test]
    fn lists_pending_sessions_in_sidebar_order() {
        let mut queue = SessionQueue::default();
        queue.replace([
            summary(
                "ob-aaaaa1",
                "2026-11-29T10:00:00Z",
                annotate_filing("A", "/b"),
            ),
            summary(
                "ob-bbbbb1",
                "2026-11-29T11:00:00Z",
                annotate_filing("B", "/a"),
            ),
            summary(
                "ob-ccccc1",
                "2026-11-29T12:00:00Z",
                annotate_filing("C", "/b"),
            ),
        ]);

        assert_eq!(
            PendingOrder::of(&queue),
            order(&["ob-ccccc1", "ob-aaaaa1", "ob-bbbbb1"])
        );
    }
}
