use obelus_protocol::{Session, SessionId, Subject};

use crate::content::MarkdownDoc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionContent {
    Annotate(MarkdownDoc),
    Review { patch: String },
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
        reason: String,
    },
}

impl SessionContent {
    pub fn of(session: &Session) -> Self {
        match session.summary.metadata.filing.subject {
            Subject::Annotate { .. } => Self::Annotate(MarkdownDoc::parse(&session.snapshot)),
            Subject::Review => Self::Review {
                patch: session.snapshot.clone(),
            },
        }
    }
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
        loaded: Result<Loaded, String>,
        show: impl FnOnce(Loaded) -> Content,
    ) {
        if !self.is_loading(id) {
            return;
        }
        let id = id.clone();
        *self = match loaded {
            Ok(loaded) => Self::Showing {
                id,
                content: show(loaded),
            },
            Err(reason) => Self::Unavailable { id, reason },
        };
    }
}

#[cfg(test)]
mod tests {
    use std::convert::identity;

    use obelus_protocol::test_support::{
        MARKDOWN_SNAPSHOT, PATCH_SNAPSHOT, annotate_filing, review_filing, session_id, summary,
    };

    use super::*;

    fn doc(source: &str) -> SessionContent {
        SessionContent::Annotate(MarkdownDoc::parse(source))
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
                patch: PATCH_SNAPSHOT.to_owned()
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

        open_session.resolve(&session_id("ob-aaaaa1"), Ok(doc("# A\n")), identity);

        assert_eq!(open_session, showing("ob-aaaaa1", "# A\n"));
    }

    #[test]
    fn a_failed_load_says_why() {
        let mut open_session: OpenSession<SessionContent> = OpenSession::default();
        let _ = open_session.open(session_id("ob-aaaaa1"));

        open_session.resolve(
            &session_id("ob-aaaaa1"),
            Err("obelusd is gone".to_owned()),
            identity,
        );

        assert_eq!(
            open_session,
            OpenSession::Unavailable {
                id: session_id("ob-aaaaa1"),
                reason: "obelusd is gone".to_owned()
            }
        );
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

        open_session.resolve(&session_id("ob-aaaaa1"), Ok(doc("# Changed\n")), identity);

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
            reason: "obelusd is gone".to_owned(),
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
