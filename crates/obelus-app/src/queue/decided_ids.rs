use std::collections::BTreeSet;

use obelus_protocol::SessionId;

use crate::queue::SessionQueue;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct DecidedIds(BTreeSet<SessionId>);

impl DecidedIds {
    pub fn of(queue: &SessionQueue) -> Self {
        Self(
            queue
                .decided_newest_first()
                .into_iter()
                .map(|decided| decided.session.metadata.id.clone())
                .collect(),
        )
    }

    pub fn contains(&self, id: &SessionId) -> bool {
        self.0.contains(id)
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::{
        annotate_decision, annotate_filing, decided, session_id, summary,
    };

    use super::*;

    #[test]
    fn holds_the_decided_sessions_and_not_the_pending_ones() {
        let mut queue = SessionQueue::default();
        queue.replace([
            summary(
                "ob-aaaaa1",
                "2026-11-29T10:00:00Z",
                annotate_filing("A", "/a"),
            ),
            decided(
                summary(
                    "ob-bbbbb1",
                    "2026-11-29T11:00:00Z",
                    annotate_filing("B", "/a"),
                ),
                annotate_decision("2026-11-29T12:00:00Z"),
            ),
        ]);

        let decided_ids = DecidedIds::of(&queue);

        assert!(decided_ids.contains(&session_id("ob-bbbbb1")));
        assert!(!decided_ids.contains(&session_id("ob-aaaaa1")));
    }
}
