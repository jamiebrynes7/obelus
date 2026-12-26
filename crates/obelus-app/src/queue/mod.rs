use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::path::Path;

use obelus_protocol::{Decision, Event, SessionId, SessionSummary};

mod decided_ids;
mod pending_order;
mod read_countdown;
pub mod read_state;

pub use decided_ids::DecidedIds;
pub use pending_order::PendingOrder;
pub use read_countdown::{READ_AFTER, ReadCountdown};

#[derive(Debug, Default)]
pub struct SessionQueue {
    by_id: BTreeMap<SessionId, SessionSummary>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SessionGroup<'a> {
    pub group: &'a Path,
    pub newest_first: Vec<&'a SessionSummary>,
}

pub struct DecidedSession<'a> {
    pub session: &'a SessionSummary,
    pub decision: &'a Decision,
}

impl SessionQueue {
    pub fn replace(&mut self, sessions: impl IntoIterator<Item = SessionSummary>) {
        self.by_id = sessions
            .into_iter()
            .map(|session| (session.metadata.id.clone(), session))
            .collect();
    }

    pub fn record(&mut self, event: Event) {
        match event {
            Event::Created { session } | Event::Decided { session } | Event::Marked { session } => {
                self.insert(session);
            }
            Event::Pruned { id } => {
                self.by_id.remove(&id);
            }
        }
    }

    pub fn is_pending(&self, id: &SessionId) -> bool {
        self.by_id.get(id).is_some_and(SessionSummary::is_pending)
    }

    pub fn has_pending(&self) -> bool {
        self.pending().next().is_some()
    }

    pub fn pending_count(&self) -> usize {
        self.pending().count()
    }

    pub fn pending_groups(&self) -> Vec<SessionGroup<'_>> {
        let mut by_group: BTreeMap<&Path, Vec<&SessionSummary>> = BTreeMap::new();
        for session in self.pending() {
            by_group
                .entry(session.metadata.filing.group.as_path())
                .or_default()
                .push(session);
        }
        let mut groups: Vec<_> = by_group
            .into_iter()
            .map(|(group, mut sessions)| {
                sessions.sort_by_key(|session| newest_first(session));
                let newest = sessions.iter().map(|session| newest_first(session).0).min();
                (
                    (newest, group),
                    SessionGroup {
                        group,
                        newest_first: sessions,
                    },
                )
            })
            .collect();
        groups.sort_by_key(|(order, _)| *order);
        groups.into_iter().map(|(_, group)| group).collect()
    }

    pub fn decided_count(&self) -> usize {
        self.by_id
            .values()
            .filter(|session| !session.is_pending())
            .count()
    }

    pub fn summary(&self, id: &SessionId) -> Option<&SessionSummary> {
        self.by_id.get(id)
    }

    pub fn decision(&self, id: &SessionId) -> Option<&Decision> {
        self.by_id.get(id)?.decision.as_ref()
    }

    pub fn decided_newest_first(&self) -> Vec<DecidedSession<'_>> {
        let mut decided: Vec<_> = self
            .by_id
            .values()
            .filter_map(|session| {
                Some(DecidedSession {
                    session,
                    decision: session.decision.as_ref()?,
                })
            })
            .collect();
        decided.sort_by_key(|decided| {
            (
                Reverse(decided.decision.decided_at),
                &decided.session.metadata.id,
            )
        });
        decided
    }

    fn pending(&self) -> impl Iterator<Item = &SessionSummary> {
        self.by_id.values().filter(|session| session.is_pending())
    }

    fn insert(&mut self, session: SessionSummary) {
        self.by_id.insert(session.metadata.id.clone(), session);
    }
}

fn newest_first(session: &SessionSummary) -> (Reverse<jiff::Timestamp>, &SessionId) {
    (Reverse(session.metadata.created_at), &session.metadata.id)
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::{
        annotate_decision, annotate_filing, decided, read_at, session_id, summary,
    };

    use super::*;

    fn session(id: &str, group: &str, created_at: &str) -> SessionSummary {
        summary(
            id,
            created_at,
            annotate_filing(&format!("Title of {id}"), group),
        )
    }

    fn queue_of(sessions: impl IntoIterator<Item = SessionSummary>) -> SessionQueue {
        let mut queue = SessionQueue::default();
        queue.replace(sessions);
        queue
    }

    fn layout(queue: &SessionQueue) -> Vec<(&str, Vec<&str>)> {
        queue
            .pending_groups()
            .into_iter()
            .map(|group| {
                (
                    group.group.to_str().unwrap(),
                    group
                        .newest_first
                        .into_iter()
                        .map(|session| session.metadata.id.as_str())
                        .collect(),
                )
            })
            .collect()
    }

    #[test]
    fn groups_sessions_newest_first_and_orders_groups_by_their_newest_session() {
        let queue = queue_of([
            session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z"),
            session("ob-bbbbb1", "/b", "2026-11-29T11:00:00Z"),
            session("ob-aaaaa2", "/a", "2026-11-29T12:00:00Z"),
        ]);

        assert_eq!(
            layout(&queue),
            [
                ("/a", vec!["ob-aaaaa2", "ob-aaaaa1"]),
                ("/b", vec!["ob-bbbbb1"]),
            ]
        );
    }

    #[test]
    fn counts_every_pending_session_across_groups() {
        let queue = queue_of([
            session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z"),
            session("ob-bbbbb1", "/b", "2026-11-29T11:00:00Z"),
            session("ob-aaaaa2", "/a", "2026-11-29T12:00:00Z"),
        ]);

        assert_eq!(queue.pending_count(), 3);
    }

    #[test]
    fn a_created_session_raises_the_count_once_however_often_it_is_recorded() {
        let filed = session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z");
        let mut queue = queue_of([]);

        queue.record(Event::Created {
            session: filed.clone(),
        });
        queue.record(Event::Created { session: filed });

        assert_eq!(queue.pending_count(), 1);
    }

    #[test]
    fn a_marked_event_replaces_the_sessions_summary() {
        let filed = session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z");
        let mut queue = queue_of([filed.clone()]);

        queue.record(Event::Marked {
            session: read_at(filed, "2026-11-29T11:00:00Z"),
        });

        let id = session_id("ob-aaaaa1");
        assert!(queue.summary(&id).unwrap().is_read());
        assert_eq!(queue.pending_count(), 1);
    }

    #[test]
    fn ties_break_by_id_within_a_group_and_by_path_across_groups() {
        let queue = queue_of([
            session("ob-zzzzzz", "/b", "2026-11-29T10:00:00Z"),
            session("ob-yyyyyy", "/b", "2026-11-29T10:00:00Z"),
            session("ob-xxxxxx", "/a", "2026-11-29T10:00:00Z"),
        ]);

        assert_eq!(
            layout(&queue),
            [
                ("/a", vec!["ob-xxxxxx"]),
                ("/b", vec!["ob-yyyyyy", "ob-zzzzzz"]),
            ]
        );
    }

    #[test]
    fn a_created_session_joins_its_group_and_can_reorder_the_groups() {
        let mut queue = queue_of([
            session("ob-aaaaa1", "/a", "2026-11-29T11:00:00Z"),
            session("ob-bbbbb1", "/b", "2026-11-29T10:00:00Z"),
        ]);

        queue.record(Event::Created {
            session: session("ob-bbbbb2", "/b", "2026-11-29T12:00:00Z"),
        });

        assert_eq!(
            layout(&queue),
            [
                ("/b", vec!["ob-bbbbb2", "ob-bbbbb1"]),
                ("/a", vec!["ob-aaaaa1"]),
            ]
        );
    }

    #[test]
    fn recording_a_session_already_listed_does_not_duplicate_it() {
        let filed = session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z");
        let mut queue = queue_of([filed.clone()]);

        queue.record(Event::Created { session: filed });

        assert_eq!(layout(&queue), [("/a", vec!["ob-aaaaa1"])]);
    }

    #[test]
    fn no_sessions_means_no_groups() {
        let queue = queue_of([]);

        assert!(!queue.has_pending());
        assert_eq!(queue.pending_count(), 0);
        assert_eq!(queue.pending_groups(), []);
    }

    #[test]
    fn replacing_the_sessions_drops_those_not_in_the_replacement() {
        let mut queue = queue_of([
            session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z"),
            session("ob-bbbbb1", "/b", "2026-11-29T11:00:00Z"),
        ]);

        queue.replace([session("ob-bbbbb1", "/b", "2026-11-29T11:00:00Z")]);

        assert_eq!(layout(&queue), [("/b", vec!["ob-bbbbb1"])]);
    }

    #[test]
    fn a_decided_session_leaves_the_pending_groups_and_the_count() {
        let staying = session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z");
        let leaving = session("ob-bbbbb1", "/b", "2026-11-29T11:00:00Z");
        let mut queue = queue_of([staying.clone(), leaving.clone()]);

        queue.record(Event::Decided {
            session: decided(leaving.clone(), annotate_decision("2026-11-29T12:00:00Z")),
        });

        assert_eq!(layout(&queue), [("/a", vec!["ob-aaaaa1"])]);
        assert_eq!(queue.pending_count(), 1);
        assert!(queue.is_pending(&staying.metadata.id));
        assert!(!queue.is_pending(&leaving.metadata.id));
    }

    #[test]
    fn a_pruned_session_is_forgotten() {
        let kept = session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z");
        let pruned = decided(
            session("ob-bbbbb1", "/a", "2026-11-29T11:00:00Z"),
            annotate_decision("2026-11-29T12:00:00Z"),
        );
        let mut queue = queue_of([kept.clone(), pruned.clone()]);

        queue.record(Event::Pruned {
            id: pruned.metadata.id,
        });

        assert_eq!(queue.by_id.into_values().collect::<Vec<_>>(), [kept]);
    }

    #[test]
    fn a_queue_lists_only_its_undecided_sessions_as_pending() {
        let queue = queue_of([
            session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z"),
            decided(
                session("ob-bbbbb1", "/a", "2026-11-29T11:00:00Z"),
                annotate_decision("2026-11-29T12:00:00Z"),
            ),
        ]);

        assert_eq!(layout(&queue), [("/a", vec!["ob-aaaaa1"])]);
        assert_eq!(queue.pending_count(), 1);
    }

    fn decided_newest_first_ids(queue: &SessionQueue) -> Vec<&str> {
        queue
            .decided_newest_first()
            .into_iter()
            .map(|decided| decided.session.metadata.id.as_str())
            .collect()
    }

    #[test]
    fn decided_sessions_are_listed_newest_decision_first_with_ties_broken_by_id() {
        let queue = queue_of([
            decided(
                session("ob-ccccc1", "/a", "2026-11-29T09:00:00Z"),
                annotate_decision("2026-11-29T12:00:00Z"),
            ),
            session("ob-ddddd1", "/a", "2026-11-29T10:00:00Z"),
            decided(
                session("ob-bbbbb1", "/b", "2026-11-29T11:00:00Z"),
                annotate_decision("2026-11-29T13:00:00Z"),
            ),
            decided(
                session("ob-aaaaa1", "/a", "2026-11-29T08:00:00Z"),
                annotate_decision("2026-11-29T12:00:00Z"),
            ),
        ]);

        assert_eq!(
            decided_newest_first_ids(&queue),
            ["ob-bbbbb1", "ob-aaaaa1", "ob-ccccc1"]
        );
    }

    #[test]
    fn a_session_decided_after_it_was_listed_joins_the_decided_with_its_decision() {
        let filed = session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z");
        let decision = annotate_decision("2026-11-29T12:00:00Z");
        let mut queue = queue_of([filed.clone()]);
        assert_eq!(queue.decision(&filed.metadata.id), None);
        assert_eq!(decided_newest_first_ids(&queue), Vec::<&str>::new());

        queue.record(Event::Decided {
            session: decided(filed.clone(), decision.clone()),
        });

        assert_eq!(queue.decision(&filed.metadata.id), Some(&decision));
        assert_eq!(decided_newest_first_ids(&queue), ["ob-aaaaa1"]);
        assert_eq!(queue.decided_count(), 1);
    }

    #[test]
    fn a_pruned_session_leaves_the_decided() {
        let pruned = decided(
            session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z"),
            annotate_decision("2026-11-29T12:00:00Z"),
        );
        let mut queue = queue_of([pruned.clone()]);

        queue.record(Event::Pruned {
            id: pruned.metadata.id.clone(),
        });

        assert_eq!(queue.decision(&pruned.metadata.id), None);
        assert_eq!(decided_newest_first_ids(&queue), Vec::<&str>::new());
    }

    #[test]
    fn a_session_the_queue_has_never_heard_of_is_not_pending() {
        let queue = queue_of([session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z")]);

        assert!(
            !queue.is_pending(
                &session("ob-zzzzz1", "/a", "2026-11-29T10:00:00Z")
                    .metadata
                    .id
            )
        );
    }
}
