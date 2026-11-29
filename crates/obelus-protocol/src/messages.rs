use std::fmt;

use serde::{Deserialize, Serialize};

use crate::session::{NewSession, Session, SessionId, SessionSummary};

pub const PROTOCOL_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientHello {
    Hello { version: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionMismatch {
    pub client: u32,
    pub daemon: u32,
}

impl fmt::Display for VersionMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "protocol version mismatch: client {}, daemon {}",
            self.client, self.daemon
        )
    }
}

impl std::error::Error for VersionMismatch {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DaemonHello {
    Hello { version: u32 },
    VersionMismatch(VersionMismatch),
    Error { message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    Create(NewSession),
    Get { id: SessionId },
    List,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    Created { id: SessionId },
    Session { session: Session },
    Sessions { sessions: Vec<SessionSummary> },
    Error { message: String },
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::json;

    use super::*;
    use crate::session::{Filing, SessionMetadata, Subject, Title};

    fn annotate_filing() -> Filing {
        Filing {
            title: Title::try_from("Spec".to_owned()).unwrap(),
            group: PathBuf::from("/repo"),
            subject: Subject::Annotate {
                path: PathBuf::from("/repo/doc.md"),
            },
        }
    }

    fn annotate_session() -> NewSession {
        NewSession {
            filing: annotate_filing(),
            snapshot: "# Doc\n".to_owned(),
        }
    }

    #[test]
    fn hello_has_its_wire_shape() {
        assert_eq!(
            serde_json::to_value(ClientHello::Hello { version: 1 }).unwrap(),
            json!({"type": "hello", "version": 1})
        );
    }

    #[test]
    fn version_mismatch_has_its_wire_shape_and_names_both_versions() {
        let mismatch = VersionMismatch {
            client: 1,
            daemon: 2,
        };
        assert_eq!(
            serde_json::to_value(DaemonHello::VersionMismatch(mismatch)).unwrap(),
            json!({"type": "version_mismatch", "client": 1, "daemon": 2})
        );
        assert_eq!(
            mismatch.to_string(),
            "protocol version mismatch: client 1, daemon 2"
        );
    }

    #[test]
    fn create_has_its_wire_shape() {
        assert_eq!(
            serde_json::to_value(Request::Create(annotate_session())).unwrap(),
            json!({
                "type": "create",
                "title": "Spec",
                "group": "/repo",
                "kind": "annotate",
                "path": "/repo/doc.md",
                "snapshot": "# Doc\n",
            })
        );
    }

    #[test]
    fn requests_roundtrip() {
        let requests = [
            Request::Create(annotate_session()),
            Request::Get {
                id: SessionId::try_from("ob-abc123".to_owned()).unwrap(),
            },
            Request::List,
        ];
        for request in requests {
            let line = serde_json::to_string(&request).unwrap();
            assert_eq!(serde_json::from_str::<Request>(&line).unwrap(), request);
        }
    }

    #[test]
    fn responses_roundtrip() {
        let id = SessionId::try_from("ob-abc123".to_owned()).unwrap();
        let summary = SessionSummary {
            metadata: SessionMetadata {
                id: id.clone(),
                created_at: "2026-11-29T10:00:00Z".parse().unwrap(),
                filing: annotate_filing(),
            },
        };
        let responses = [
            Response::Created { id },
            Response::Session {
                session: Session {
                    summary: summary.clone(),
                    snapshot: "# Doc\n".to_owned(),
                },
            },
            Response::Sessions {
                sessions: vec![summary],
            },
            Response::Error {
                message: "unknown session".to_owned(),
            },
        ];
        for response in responses {
            let line = serde_json::to_string(&response).unwrap();
            assert_eq!(serde_json::from_str::<Response>(&line).unwrap(), response);
        }
    }

    #[test]
    fn create_with_empty_title_is_rejected_on_the_wire() {
        let line = r#"{"type":"create","title":"","group":"/r","kind":"annotate","path":"/r/a.md","snapshot":""}"#;
        assert!(serde_json::from_str::<Request>(line).is_err());
    }
}
