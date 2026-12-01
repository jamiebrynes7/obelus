use obelus_protocol::{Decision, SessionId};
use serde::Serialize;

use crate::exit::Exit;

#[derive(Serialize)]
#[serde(untagged)]
pub enum Output {
    Filed(Filed),
    Waited(Waited),
}

impl Output {
    pub fn render(&self) -> String {
        serde_json::to_string(self).expect("CLI output types serialize to JSON infallibly")
    }

    pub fn exit_code(&self) -> Exit {
        match self {
            Self::Filed(_) | Self::Waited(Waited::Decided(_)) => Exit::Success,
            Self::Waited(Waited::Pending(_)) => Exit::TimedOut,
        }
    }
}

#[derive(Serialize)]
pub struct Filed {
    id: String,
}

impl From<SessionId> for Filed {
    fn from(id: SessionId) -> Self {
        Self {
            id: id.as_str().to_owned(),
        }
    }
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum Waited {
    Decided(Decided),
    Pending(Pending),
}

#[derive(Serialize)]
pub struct Decided {
    id: SessionId,
    #[serde(flatten)]
    decision: Decision,
}

impl Decided {
    pub fn new(id: SessionId, decision: Decision) -> Self {
        Self { id, decision }
    }
}

#[derive(Serialize)]
pub struct Pending {
    id: SessionId,
    status: PendingStatus,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum PendingStatus {
    Pending,
}

impl Pending {
    pub fn new(id: SessionId) -> Self {
        Self {
            id,
            status: PendingStatus::Pending,
        }
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::{annotate_decision, session_id};

    use super::*;

    #[test]
    fn filed_renders_as_an_object_holding_only_the_id() {
        let id = session_id("ob-abc123");

        assert_eq!(
            Output::Filed(Filed::from(id)).render(),
            r#"{"id":"ob-abc123"}"#
        );
    }

    #[test]
    fn a_decision_renders_as_the_spec_decision_with_its_id_and_exits_zero() {
        let waited = Output::Waited(Waited::Decided(Decided::new(
            session_id("ob-abc123"),
            annotate_decision("2026-11-29T12:00:00Z"),
        )));

        assert_eq!(
            waited.render(),
            r#"{"id":"ob-abc123","decision":"approved","annotations":[{"file":"/repo/doc.md","lines":[3,3],"quote":"Some prose.","comment":"a nit"}],"decided_at":"2026-11-29T12:00:00Z"}"#
        );
        assert_eq!(waited.exit_code(), Exit::Success);
    }

    #[test]
    fn a_pending_session_renders_its_status_and_exits_three() {
        let waited = Output::Waited(Waited::Pending(Pending::new(session_id("ob-abc123"))));

        assert_eq!(waited.render(), r#"{"id":"ob-abc123","status":"pending"}"#);
        assert_eq!(waited.exit_code(), Exit::TimedOut);
    }
}
