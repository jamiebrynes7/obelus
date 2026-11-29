use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::path::Path;

use obelus_protocol::{Event, SessionId, SessionSummary};

#[derive(Debug, Default)]
pub struct PendingSessions {
    by_id: BTreeMap<SessionId, SessionSummary>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SessionGroup<'a> {
    pub group: &'a Path,
    pub newest_first: Vec<&'a SessionSummary>,
}

impl PendingSessions {
    pub fn new(sessions: impl IntoIterator<Item = SessionSummary>) -> Self {
        let mut pending = Self::default();
        for session in sessions {
            pending.insert(session);
        }
        pending
    }

    pub fn record(&mut self, event: Event) {
        match event {
            Event::Created { session } => self.insert(session),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    pub fn groups(&self) -> Vec<SessionGroup<'_>> {
        let mut by_group: BTreeMap<&Path, Vec<&SessionSummary>> = BTreeMap::new();
        for session in self.by_id.values() {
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

    fn insert(&mut self, session: SessionSummary) {
        self.by_id.insert(session.metadata.id.clone(), session);
    }
}

fn newest_first(session: &SessionSummary) -> (Reverse<jiff::Timestamp>, &SessionId) {
    (Reverse(session.metadata.created_at), &session.metadata.id)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use obelus_protocol::{Filing, SessionMetadata, Subject, Title};

    use super::*;

    fn session(id: &str, group: &str, created_at: &str) -> SessionSummary {
        SessionSummary {
            metadata: SessionMetadata {
                id: SessionId::try_from(id.to_owned()).unwrap(),
                created_at: created_at.parse().unwrap(),
                filing: Filing {
                    title: Title::try_from(format!("Title of {id}")).unwrap(),
                    group: PathBuf::from(group),
                    subject: Subject::Annotate {
                        path: PathBuf::from(group).join("doc.md"),
                    },
                },
            },
        }
    }

    fn layout(pending: &PendingSessions) -> Vec<(&str, Vec<&str>)> {
        pending
            .groups()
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
        let pending = PendingSessions::new([
            session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z"),
            session("ob-bbbbb1", "/b", "2026-11-29T11:00:00Z"),
            session("ob-aaaaa2", "/a", "2026-11-29T12:00:00Z"),
        ]);

        assert_eq!(
            layout(&pending),
            [
                ("/a", vec!["ob-aaaaa2", "ob-aaaaa1"]),
                ("/b", vec!["ob-bbbbb1"]),
            ]
        );
    }

    #[test]
    fn ties_break_by_id_within_a_group_and_by_path_across_groups() {
        let pending = PendingSessions::new([
            session("ob-zzzzzz", "/b", "2026-11-29T10:00:00Z"),
            session("ob-yyyyyy", "/b", "2026-11-29T10:00:00Z"),
            session("ob-xxxxxx", "/a", "2026-11-29T10:00:00Z"),
        ]);

        assert_eq!(
            layout(&pending),
            [
                ("/a", vec!["ob-xxxxxx"]),
                ("/b", vec!["ob-yyyyyy", "ob-zzzzzz"]),
            ]
        );
    }

    #[test]
    fn a_created_session_joins_its_group_and_can_reorder_the_groups() {
        let mut pending = PendingSessions::new([
            session("ob-aaaaa1", "/a", "2026-11-29T11:00:00Z"),
            session("ob-bbbbb1", "/b", "2026-11-29T10:00:00Z"),
        ]);

        pending.record(Event::Created {
            session: session("ob-bbbbb2", "/b", "2026-11-29T12:00:00Z"),
        });

        assert_eq!(
            layout(&pending),
            [
                ("/b", vec!["ob-bbbbb2", "ob-bbbbb1"]),
                ("/a", vec!["ob-aaaaa1"]),
            ]
        );
    }

    #[test]
    fn recording_a_session_already_listed_does_not_duplicate_it() {
        let filed = session("ob-aaaaa1", "/a", "2026-11-29T10:00:00Z");
        let mut pending = PendingSessions::new([filed.clone()]);

        pending.record(Event::Created { session: filed });

        assert_eq!(layout(&pending), [("/a", vec!["ob-aaaaa1"])]);
    }

    #[test]
    fn no_sessions_means_no_groups() {
        let pending = PendingSessions::new([]);

        assert!(pending.is_empty());
        assert_eq!(pending.groups(), []);
    }
}
