use std::collections::HashMap;
use std::path::PathBuf;

use obelus_client::ClientError;
use obelus_protocol::{AttachmentDetails, ErrorCode, Session, SessionId, Subject};

use crate::content::MarkdownDoc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionContent {
    Annotate(AnnotatedDoc),
    Review {
        patch: String,
        description: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnotatedDoc {
    pub path: PathBuf,
    pub doc: MarkdownDoc,
    pub attachments: HashMap<String, AttachmentDetails>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub enum OpenSession<Content> {
    #[default]
    Nothing,
    Loading {
        id: SessionId,
    },
    Showing {
        id: SessionId,
        content: Content,
    },
    Unavailable {
        id: SessionId,
        failure: LoadFailure,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadFailure {
    DaemonGone { reason: String },
    Rejected { code: ErrorCode, reason: String },
    Failed { reason: String },
}

impl From<&anyhow::Error> for LoadFailure {
    fn from(error: &anyhow::Error) -> Self {
        match error.downcast_ref::<ClientError>() {
            Some(gone) if gone.is_daemon_gone() => Self::DaemonGone {
                reason: error.to_string(),
            },
            Some(ClientError::RequestRejected { code, .. }) => Self::Rejected {
                code: *code,
                reason: error.to_string(),
            },
            _ => Self::Failed {
                reason: error.to_string(),
            },
        }
    }
}

impl From<ClientError> for LoadFailure {
    fn from(error: ClientError) -> Self {
        Self::from(&anyhow::Error::from(error))
    }
}

impl SessionContent {
    pub fn of(session: &Session) -> Self {
        match &session.summary.metadata.filing.subject {
            Subject::Annotate { path } => {
                let attachments: HashMap<String, AttachmentDetails> = session
                    .attachments
                    .iter()
                    .map(|attachment| (attachment.name.clone(), attachment.details))
                    .collect();
                Self::Annotate(AnnotatedDoc {
                    path: path.clone(),
                    doc: MarkdownDoc::parse_with_attachments(&session.snapshot, &|name| {
                        attachments.contains_key(name)
                    }),
                    attachments,
                })
            }
            Subject::Review => Self::Review {
                patch: session.snapshot.clone(),
                description: session.description.clone().map(String::from),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolved {
    Shown,
    Unavailable,
    Dropped,
}

impl<Content> OpenSession<Content> {
    pub fn open_id(&self) -> Option<&SessionId> {
        match self {
            Self::Nothing => None,
            Self::Loading { id } | Self::Showing { id, .. } | Self::Unavailable { id, .. } => {
                Some(id)
            }
        }
    }

    pub fn is_loading(&self, id: &SessionId) -> bool {
        matches!(self, Self::Loading { id: current } if current == id)
    }

    pub fn id_waiting_for_daemon(&self) -> Option<&SessionId> {
        match self {
            Self::Unavailable {
                id,
                failure: LoadFailure::DaemonGone { .. },
            } => Some(id),
            _ => None,
        }
    }

    #[must_use = "an opened session that needs loading has to be fetched"]
    pub fn open(&mut self, id: SessionId) -> bool {
        let already_has_it = matches!(
            self,
            Self::Loading { id: current } | Self::Showing { id: current, .. } if *current == id
        );
        if already_has_it {
            return false;
        }
        *self = Self::Loading { id };
        true
    }

    pub fn close(&mut self) {
        *self = Self::Nothing;
    }

    pub fn resolve<Loaded>(
        &mut self,
        id: &SessionId,
        loaded: Result<Loaded, LoadFailure>,
        show: impl FnOnce(Loaded) -> Content,
    ) -> Resolved {
        if !self.is_loading(id) {
            return Resolved::Dropped;
        }
        let id = id.clone();
        let (resolved, now) = match loaded {
            Ok(loaded) => (
                Resolved::Shown,
                Self::Showing {
                    id,
                    content: show(loaded),
                },
            ),
            Err(failure) => (Resolved::Unavailable, Self::Unavailable { id, failure }),
        };
        *self = now;
        resolved
    }
}

#[cfg(test)]
mod tests {
    use std::convert::identity;
    use std::time::Duration;

    use obelus_protocol::test_support::{
        MARKDOWN_SNAPSHOT, PATCH_SNAPSHOT, annotate_filing, review_filing, session_id, summary,
    };

    use super::*;

    fn doc(source: &str) -> SessionContent {
        SessionContent::Annotate(AnnotatedDoc {
            path: PathBuf::from("/repo/doc.md"),
            doc: MarkdownDoc::parse(source),
            attachments: HashMap::new(),
        })
    }

    fn showing(id: &str, source: &str) -> OpenSession<SessionContent> {
        OpenSession::Showing {
            id: session_id(id),
            content: doc(source),
        }
    }

    fn filed(filing: obelus_protocol::Filing, snapshot: &str) -> Session {
        Session {
            summary: summary("ob-aaaaa1", "2026-11-29T10:00:00Z", filing),
            snapshot: snapshot.to_owned(),
            description: None,
            attachments: Vec::new(),
        }
    }

    #[test]
    fn an_annotate_session_is_read_as_markdown() {
        let session = filed(annotate_filing("Spec", "/repo"), MARKDOWN_SNAPSHOT);

        assert_eq!(SessionContent::of(&session), doc(MARKDOWN_SNAPSHOT));
    }

    #[test]
    fn a_review_session_keeps_its_patch() {
        let session = filed(review_filing("Change", "/repo"), PATCH_SNAPSHOT);

        assert_eq!(
            SessionContent::of(&session),
            SessionContent::Review {
                patch: PATCH_SNAPSHOT.to_owned(),
                description: None,
            }
        );
    }

    #[test]
    fn a_review_session_keeps_its_description() {
        let session = Session {
            description: Some("Start with `a.txt`.\n".parse().unwrap()),
            ..filed(review_filing("Change", "/repo"), PATCH_SNAPSHOT)
        };

        assert_eq!(
            SessionContent::of(&session),
            SessionContent::Review {
                patch: PATCH_SNAPSHOT.to_owned(),
                description: Some("Start with `a.txt`.\n".parse().unwrap()),
            }
        );
    }

    #[test]
    fn opening_a_new_session_starts_loading_it() {
        let mut open_session: OpenSession<SessionContent> = OpenSession::default();

        assert!(open_session.open(session_id("ob-aaaaa1")));
        assert_eq!(
            open_session,
            OpenSession::Loading {
                id: session_id("ob-aaaaa1")
            }
        );
        assert_eq!(open_session.open_id(), Some(&session_id("ob-aaaaa1")));
    }

    #[test]
    fn only_the_session_being_opened_is_loading() {
        let mut open_session: OpenSession<SessionContent> = OpenSession::default();
        assert!(!open_session.is_loading(&session_id("ob-aaaaa1")));

        let _ = open_session.open(session_id("ob-aaaaa1"));
        assert!(open_session.is_loading(&session_id("ob-aaaaa1")));
        assert!(!open_session.is_loading(&session_id("ob-bbbbb1")));

        open_session.resolve(&session_id("ob-aaaaa1"), Ok(doc("# A\n")), identity);
        assert!(!open_session.is_loading(&session_id("ob-aaaaa1")));
    }

    #[test]
    fn a_loaded_session_is_shown() {
        let mut open_session: OpenSession<SessionContent> = OpenSession::default();
        let _ = open_session.open(session_id("ob-aaaaa1"));

        let resolved = open_session.resolve(&session_id("ob-aaaaa1"), Ok(doc("# A\n")), identity);

        assert_eq!(resolved, Resolved::Shown);
        assert_eq!(open_session, showing("ob-aaaaa1", "# A\n"));
    }

    #[test]
    fn a_failed_load_says_why() {
        let mut open_session: OpenSession<SessionContent> = OpenSession::default();
        let _ = open_session.open(session_id("ob-aaaaa1"));

        open_session.resolve(&session_id("ob-aaaaa1"), Err(unknown_session()), identity);

        assert_eq!(
            open_session,
            OpenSession::Unavailable {
                id: session_id("ob-aaaaa1"),
                failure: unknown_session()
            }
        );
    }

    fn unknown_session() -> LoadFailure {
        LoadFailure::Rejected {
            code: ErrorCode::UnknownSession,
            reason: "obelusd: unknown session ob-aaaaa1".to_owned(),
        }
    }

    fn daemon_gone() -> LoadFailure {
        LoadFailure::DaemonGone {
            reason: "obelusd closed the connection".to_owned(),
        }
    }

    #[test]
    fn a_daemon_that_went_away_says_why() {
        assert_eq!(LoadFailure::from(ClientError::Disconnected), daemon_gone());
    }

    #[test]
    fn a_rejected_request_keeps_its_error_code() {
        let rejection = ClientError::RequestRejected {
            code: ErrorCode::UnknownSession,
            message: "unknown session ob-aaaaa1".to_owned(),
        };

        assert_eq!(LoadFailure::from(rejection), unknown_session());
    }

    #[test]
    fn a_rejected_handshake_is_not_about_the_session() {
        let rejection = ClientError::HandshakeRejected {
            code: ErrorCode::Storage,
            message: "store unavailable".to_owned(),
        };

        assert_eq!(
            LoadFailure::from(rejection),
            LoadFailure::Failed {
                reason: "obelusd rejected the handshake: store unavailable".to_owned()
            }
        );
    }

    #[test]
    fn any_other_failure_says_why() {
        let timed_out = ClientError::TimedOut {
            after: Duration::from_secs(5),
        };

        assert_eq!(
            LoadFailure::from(timed_out),
            LoadFailure::Failed {
                reason: "obelusd did not reply within 5s".to_owned()
            }
        );
        assert_eq!(
            LoadFailure::from(&anyhow::anyhow!("the fetch call stopped before it replied")),
            LoadFailure::Failed {
                reason: "the fetch call stopped before it replied".to_owned()
            }
        );
    }

    #[test]
    fn only_a_session_the_daemon_could_not_be_reached_for_waits_for_it() {
        let waiting: OpenSession<SessionContent> = OpenSession::Unavailable {
            id: session_id("ob-aaaaa1"),
            failure: daemon_gone(),
        };
        let rejected: OpenSession<SessionContent> = OpenSession::Unavailable {
            id: session_id("ob-aaaaa1"),
            failure: unknown_session(),
        };

        assert_eq!(
            waiting.id_waiting_for_daemon(),
            Some(&session_id("ob-aaaaa1"))
        );
        assert_eq!(rejected.id_waiting_for_daemon(), None);
        assert_eq!(showing("ob-aaaaa1", "# A\n").id_waiting_for_daemon(), None);
    }

    #[test]
    fn a_load_that_lands_after_another_session_was_opened_is_dropped() {
        let mut open_session: OpenSession<SessionContent> = OpenSession::default();
        let _ = open_session.open(session_id("ob-aaaaa1"));
        let _ = open_session.open(session_id("ob-bbbbb1"));

        open_session.resolve(&session_id("ob-aaaaa1"), Ok(doc("# A\n")), identity);

        assert_eq!(
            open_session,
            OpenSession::Loading {
                id: session_id("ob-bbbbb1")
            }
        );
    }

    #[test]
    fn a_dropped_load_is_never_shown() {
        let mut open_session: OpenSession<SessionContent> = OpenSession::default();
        let _ = open_session.open(session_id("ob-aaaaa1"));
        let _ = open_session.open(session_id("ob-bbbbb1"));

        open_session.resolve(&session_id("ob-aaaaa1"), Ok(doc("# A\n")), |_| {
            panic!("a dropped load was shown")
        });
    }

    #[test]
    fn a_load_that_lands_after_the_session_is_shown_is_dropped() {
        let mut open_session = showing("ob-aaaaa1", "# A\n");

        let resolved =
            open_session.resolve(&session_id("ob-aaaaa1"), Ok(doc("# Changed\n")), identity);

        assert_eq!(resolved, Resolved::Dropped);
        assert_eq!(open_session, showing("ob-aaaaa1", "# A\n"));
    }

    #[test]
    fn reopening_the_shown_or_loading_session_does_not_load_it_again() {
        let mut shown = showing("ob-aaaaa1", "# A\n");
        assert!(!shown.open(session_id("ob-aaaaa1")));
        assert_eq!(shown, showing("ob-aaaaa1", "# A\n"));

        let mut loading: OpenSession<SessionContent> = OpenSession::default();
        let _ = loading.open(session_id("ob-aaaaa1"));
        assert!(!loading.open(session_id("ob-aaaaa1")));
    }

    #[test]
    fn closing_the_open_session_shows_nothing() {
        let mut open_session = showing("ob-aaaaa1", "# A\n");

        open_session.close();

        assert_eq!(open_session, OpenSession::Nothing);
    }

    #[test]
    fn reopening_an_unavailable_session_retries_it() {
        let mut open_session: OpenSession<SessionContent> = OpenSession::Unavailable {
            id: session_id("ob-aaaaa1"),
            failure: daemon_gone(),
        };

        assert!(open_session.open(session_id("ob-aaaaa1")));
        assert_eq!(
            open_session,
            OpenSession::Loading {
                id: session_id("ob-aaaaa1")
            }
        );
    }
}
