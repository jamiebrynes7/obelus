use std::process::{ExitCode, Termination};

use obelus_protocol::{Decision, SessionId};
use serde::Serialize;

#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum Output {
    Filed(Filed),
    Decided(Decided),
    Pending(Pending),
}

impl Output {
    pub(crate) fn render(&self) -> String {
        serde_json::to_string(self).expect("CLI output types serialize to JSON infallibly")
    }

    pub(crate) fn exit_code(&self) -> Exit {
        match self {
            Self::Filed(_) | Self::Decided(_) => Exit::Success,
            Self::Pending(_) => Exit::TimedOut,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Exit {
    Success = 0,
    Local = 1,
    Daemon = 2,
    TimedOut = 3,
}

impl Termination for Exit {
    fn report(self) -> ExitCode {
        ExitCode::from(self as u8)
    }
}

#[derive(Serialize)]
pub(crate) struct Filed {
    id: SessionId,
}

impl From<SessionId> for Filed {
    fn from(id: SessionId) -> Self {
        Self { id }
    }
}

#[derive(Serialize)]
pub(crate) struct Decided {
    id: SessionId,
    #[serde(flatten)]
    decision: Decision,
}

impl Decided {
    pub(crate) fn new(id: SessionId, decision: Decision) -> Self {
        Self { id, decision }
    }
}

#[derive(Serialize)]
pub(crate) struct Pending {
    id: SessionId,
    status: PendingStatus,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum PendingStatus {
    Pending,
}

impl Pending {
    pub(crate) fn new(id: SessionId) -> Self {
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
    fn exits_map_to_the_codes_the_spec_assigns() {
        assert_eq!(Exit::Success as u8, 0);
        assert_eq!(Exit::Local as u8, 1);
        assert_eq!(Exit::Daemon as u8, 2);
        assert_eq!(Exit::TimedOut as u8, 3);
    }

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
        let waited = Output::Decided(Decided::new(
            session_id("ob-abc123"),
            annotate_decision("2026-11-29T12:00:00Z"),
        ));

        assert_eq!(
            waited.render(),
            r#"{"id":"ob-abc123","decision":"approved","annotations":[{"file":"/repo/doc.md","lines":[3,3],"quote":"Some prose.","comment":"a nit"}],"decided_at":"2026-11-29T12:00:00Z"}"#
        );
        assert_eq!(waited.exit_code(), Exit::Success);
    }

    #[test]
    fn a_pending_session_renders_its_status_and_exits_three() {
        let waited = Output::Pending(Pending::new(session_id("ob-abc123")));

        assert_eq!(waited.render(), r#"{"id":"ob-abc123","status":"pending"}"#);
        assert_eq!(waited.exit_code(), Exit::TimedOut);
    }
}
