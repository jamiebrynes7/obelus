use std::fmt;

use serde::{Deserialize, Serialize};

use crate::attachment::{AttachmentData, AttachmentKind};
use crate::decision::{Decision, Ruling};
use crate::session::{NewSession, Session, SessionId, SessionSummary};

pub const PROTOCOL_VERSION: u32 = 6;

pub const MAX_REQUEST_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("request exceeds the {MAX_REQUEST_BYTES} byte limit")]
pub struct RequestTooLarge;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientHello {
    Hello { version: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[error("protocol version mismatch: client {client}, daemon {daemon}")]
pub struct VersionMismatch {
    pub client: u32,
    pub daemon: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    UnknownSession,
    AlreadyDecided,
    MalformedRequest,
    UnusableContent,
    RequestTooLarge,
    Storage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DaemonHello {
    Hello { version: u32 },
    VersionMismatch(VersionMismatch),
    Error { code: ErrorCode, message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    Create(NewSession),
    Attach {
        id: SessionId,
        name: String,
        data: AttachmentData,
    },
    Commit {
        id: SessionId,
    },
    Get {
        id: SessionId,
    },
    Attachment {
        id: SessionId,
        name: String,
    },
    List,
    Decide {
        id: SessionId,
        #[serde(flatten)]
        ruling: Ruling,
    },
    Decision {
        id: SessionId,
    },
    Mark {
        id: SessionId,
        read: bool,
    },
    Subscribe,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    Created {
        id: SessionId,
    },
    Attached,
    Committed,
    Session {
        session: Box<Session>,
    },
    Attachment {
        kind: AttachmentKind,
        data: AttachmentData,
    },
    Sessions {
        sessions: Vec<SessionSummary>,
    },
    Subscribed {
        sessions: Vec<SessionSummary>,
    },
    Decided {
        decision: Decision,
    },
    Pending,
    Marked,
    Error {
        code: ErrorCode,
        message: String,
    },
}

impl Response {
    pub fn malformed(reason: impl fmt::Display) -> Self {
        Self::Error {
            code: ErrorCode::MalformedRequest,
            message: format!("malformed request: {reason}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Created { session: SessionSummary },
    Decided { session: SessionSummary },
    Pruned { id: SessionId },
    Marked { session: SessionSummary },
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::test_support::{
        MARKDOWN_SNAPSHOT, PATCH_SNAPSHOT, annotate_decision, annotate_filing, annotate_session,
        decided, image_details, png_header, read_at, review_decision, review_filing,
        review_session, session_id, summary,
    };
    use crate::{Attachment, AttachmentData, AttachmentDeclaration, AttachmentKind, Verdict};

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
    fn error_response_has_its_wire_shape() {
        let error = Response::Error {
            code: ErrorCode::UnknownSession,
            message: "unknown session ob-abc123".to_owned(),
        };
        assert_eq!(
            serde_json::to_value(error).unwrap(),
            json!({
                "type": "error",
                "code": "unknown_session",
                "message": "unknown session ob-abc123",
            })
        );
    }

    #[test]
    fn daemon_hello_error_has_the_same_wire_shape_as_a_response_error() {
        let error = DaemonHello::Error {
            code: ErrorCode::MalformedRequest,
            message: "expected hello".to_owned(),
        };
        assert_eq!(
            serde_json::to_value(error).unwrap(),
            json!({
                "type": "error",
                "code": "malformed_request",
                "message": "expected hello",
            })
        );
    }

    fn wire_name_that_bumps_the_protocol_version_when_added(code: ErrorCode) -> &'static str {
        match code {
            ErrorCode::UnknownSession => "unknown_session",
            ErrorCode::AlreadyDecided => "already_decided",
            ErrorCode::MalformedRequest => "malformed_request",
            ErrorCode::UnusableContent => "unusable_content",
            ErrorCode::RequestTooLarge => "request_too_large",
            ErrorCode::Storage => "storage",
        }
    }

    #[test]
    fn every_error_code_has_its_wire_name() {
        let codes = [
            ErrorCode::UnknownSession,
            ErrorCode::AlreadyDecided,
            ErrorCode::MalformedRequest,
            ErrorCode::UnusableContent,
            ErrorCode::RequestTooLarge,
            ErrorCode::Storage,
        ];
        for code in codes {
            let wire = wire_name_that_bumps_the_protocol_version_when_added(code);
            assert_eq!(serde_json::to_value(code).unwrap(), json!(wire));
            assert_eq!(
                serde_json::from_value::<ErrorCode>(json!(wire)).unwrap(),
                code
            );
        }
    }

    #[test]
    fn create_has_its_wire_shape() {
        assert_eq!(
            serde_json::to_value(Request::Create(annotate_session("Spec", "/repo"))).unwrap(),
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
    fn create_declares_its_attachments_beside_the_snapshot() {
        let doc = NewSession {
            attachments: vec![AttachmentDeclaration {
                name: "shots/queue.png".to_owned(),
                kind: AttachmentKind::Image,
            }],
            ..annotate_session("Spec", "/repo")
        };

        assert_eq!(
            serde_json::to_value(Request::Create(doc)).unwrap(),
            json!({
                "type": "create",
                "title": "Spec",
                "group": "/repo",
                "kind": "annotate",
                "path": "/repo/doc.md",
                "snapshot": "# Doc\n",
                "attachments": [{"name": "shots/queue.png", "kind": "image"}],
            })
        );
    }

    #[test]
    fn a_create_sent_without_attachments_reads_as_declaring_none() {
        let line = r#"{"type":"create","title":"Spec","group":"/r","kind":"annotate","path":"/r/a.md","snapshot":""}"#;

        let Request::Create(new_session) = serde_json::from_str(line).unwrap() else {
            panic!("a create request did not decode as one");
        };

        assert_eq!(new_session.attachments, []);
    }

    #[test]
    fn attach_carries_the_bytes_as_base64() {
        let request = Request::Attach {
            id: session_id("ob-abc123"),
            name: "shots/queue.png".to_owned(),
            data: AttachmentData::new(b"\x89PNG".to_vec()),
        };

        assert_eq!(
            serde_json::to_value(request).unwrap(),
            json!({
                "type": "attach",
                "id": "ob-abc123",
                "name": "shots/queue.png",
                "data": "iVBORw==",
            })
        );
    }

    #[test]
    fn commit_and_attachment_requests_have_their_wire_shapes() {
        assert_eq!(
            serde_json::to_value(Request::Commit {
                id: session_id("ob-abc123")
            })
            .unwrap(),
            json!({"type": "commit", "id": "ob-abc123"})
        );
        assert_eq!(
            serde_json::to_value(Request::Attachment {
                id: session_id("ob-abc123"),
                name: "shots/queue.png".to_owned(),
            })
            .unwrap(),
            json!({"type": "attachment", "id": "ob-abc123", "name": "shots/queue.png"})
        );
    }

    #[test]
    fn attachment_answers_with_its_kind_and_bytes() {
        let response = Response::Attachment {
            kind: AttachmentKind::Image,
            data: AttachmentData::new(b"\x89PNG".to_vec()),
        };

        assert_eq!(
            serde_json::to_value(response).unwrap(),
            json!({"type": "attachment", "kind": "image", "data": "iVBORw=="})
        );
    }

    #[test]
    fn a_session_lists_its_attachments_without_their_bytes() {
        let session = Session {
            summary: summary(
                "ob-abc123",
                "2026-11-29T10:00:00Z",
                annotate_filing("Spec", "/repo"),
            ),
            snapshot: MARKDOWN_SNAPSHOT.to_owned(),
            description: None,
            attachments: vec![Attachment {
                name: "shots/queue.png".to_owned(),
                details: image_details(640, 480),
            }],
        };

        let json = serde_json::to_value(&session).unwrap();

        assert_eq!(
            json["attachments"],
            json!([{"name": "shots/queue.png", "kind": "image", "width": 640, "height": 480}])
        );
    }

    #[test]
    fn a_review_created_with_a_description_carries_it_beside_the_snapshot() {
        let review = NewSession {
            description: Some("Start with `a.txt`.\n".parse().unwrap()),
            ..review_session("Diff", "/repo")
        };

        assert_eq!(
            serde_json::to_value(Request::Create(review)).unwrap(),
            json!({
                "type": "create",
                "title": "Diff",
                "group": "/repo",
                "kind": "review",
                "snapshot": PATCH_SNAPSHOT,
                "description": "Start with `a.txt`.\n",
            })
        );
    }

    #[test]
    fn a_session_sent_without_a_description_reads_as_having_none() {
        let line = format!(
            r#"{{"type":"session","session":{{"id":"ob-abc123","created_at":"2026-11-29T10:00:00Z","title":"Diff","group":"/repo","kind":"review","snapshot":{}}}}}"#,
            serde_json::to_string(PATCH_SNAPSHOT).unwrap()
        );

        let Response::Session { session } = serde_json::from_str(&line).unwrap() else {
            panic!("a session response did not decode as one");
        };

        assert_eq!(session.description, None);
    }

    #[test]
    fn decide_carries_the_ruling_beside_the_id() {
        let request = Request::Decide {
            id: session_id("ob-abc123"),
            ruling: Ruling {
                verdict: Verdict::Dismissed,
                comment: Some("not needed".to_owned()),
                annotations: vec![],
            },
        };

        assert_eq!(
            serde_json::to_value(request).unwrap(),
            json!({
                "type": "decide",
                "id": "ob-abc123",
                "decision": "dismissed",
                "comment": "not needed",
                "annotations": [],
            })
        );
    }

    #[test]
    fn decision_answers_have_their_wire_shapes() {
        assert_eq!(
            serde_json::to_value(Response::Pending).unwrap(),
            json!({"type": "pending"})
        );
        assert_eq!(
            serde_json::to_value(Response::Decided {
                decision: review_decision("2026-11-29T12:00:00Z"),
            })
            .unwrap()["decision"]["decision"],
            json!("changes_requested")
        );
    }

    #[test]
    fn requests_roundtrip() {
        let requests = [
            Request::Create(annotate_session("Spec", "/repo")),
            Request::Create(NewSession {
                attachments: vec![AttachmentDeclaration {
                    name: "shots/queue.png".to_owned(),
                    kind: AttachmentKind::Image,
                }],
                ..annotate_session("Spec", "/repo")
            }),
            Request::Attach {
                id: session_id("ob-abc123"),
                name: "shots/queue.png".to_owned(),
                data: AttachmentData::new(png_header(640, 480)),
            },
            Request::Commit {
                id: session_id("ob-abc123"),
            },
            Request::Get {
                id: session_id("ob-abc123"),
            },
            Request::Attachment {
                id: session_id("ob-abc123"),
                name: "shots/queue.png".to_owned(),
            },
            Request::List,
            Request::Decide {
                id: session_id("ob-abc123"),
                ruling: review_decision("2026-11-29T12:00:00Z").ruling,
            },
            Request::Decision {
                id: session_id("ob-abc123"),
            },
            Request::Mark {
                id: session_id("ob-abc123"),
                read: true,
            },
            Request::Subscribe,
        ];
        for request in requests {
            let line = serde_json::to_string(&request).unwrap();
            assert_eq!(serde_json::from_str::<Request>(&line).unwrap(), request);
        }
    }

    #[test]
    fn responses_roundtrip() {
        let filed = summary(
            "ob-abc123",
            "2026-11-29T10:00:00Z",
            annotate_filing("Spec", "/repo"),
        );
        let responses = [
            Response::Created {
                id: session_id("ob-abc123"),
            },
            Response::Attached,
            Response::Committed,
            Response::Session {
                session: Box::new(Session {
                    summary: filed.clone(),
                    snapshot: MARKDOWN_SNAPSHOT.to_owned(),
                    description: None,
                    attachments: vec![Attachment {
                        name: "shots/queue.png".to_owned(),
                        details: image_details(640, 480),
                    }],
                }),
            },
            Response::Attachment {
                kind: AttachmentKind::Image,
                data: AttachmentData::new(png_header(640, 480)),
            },
            Response::Session {
                session: Box::new(Session {
                    summary: summary(
                        "ob-abc124",
                        "2026-11-29T10:00:00Z",
                        review_filing("Diff", "/repo"),
                    ),
                    snapshot: PATCH_SNAPSHOT.to_owned(),
                    description: Some("Start with `a.txt`.\n".parse().unwrap()),
                    attachments: Vec::new(),
                }),
            },
            Response::Sessions {
                sessions: vec![filed.clone()],
            },
            Response::Subscribed {
                sessions: vec![filed],
            },
            Response::Decided {
                decision: review_decision("2026-11-29T12:00:00Z"),
            },
            Response::Pending,
            Response::Marked,
            Response::Error {
                code: ErrorCode::UnknownSession,
                message: "unknown session ob-abc123".to_owned(),
            },
        ];
        for response in responses {
            let line = serde_json::to_string(&response).unwrap();
            assert_eq!(serde_json::from_str::<Response>(&line).unwrap(), response);
        }
    }

    #[test]
    fn created_event_has_its_wire_shape() {
        let session = summary(
            "ob-abc123",
            "2026-11-29T10:00:00Z",
            annotate_filing("Spec", "/repo"),
        );
        let event = Event::Created { session };
        let json = serde_json::to_value(&event).unwrap();
        assert_eq!(
            json,
            json!({
                "type": "created",
                "session": {
                    "id": "ob-abc123",
                    "created_at": "2026-11-29T10:00:00Z",
                    "title": "Spec",
                    "group": "/repo",
                    "kind": "annotate",
                    "path": "/repo/doc.md",
                },
            })
        );
        assert_eq!(serde_json::from_value::<Event>(json).unwrap(), event);
    }

    #[test]
    fn decided_event_carries_the_summary_with_its_decision() {
        let session = decided(
            summary(
                "ob-abc123",
                "2026-11-29T10:00:00Z",
                annotate_filing("Spec", "/repo"),
            ),
            annotate_decision("2026-11-29T12:00:00Z"),
        );
        let event = Event::Decided { session };
        let json = serde_json::to_value(&event).unwrap();
        assert_eq!(json["type"], json!("decided"));
        assert_eq!(json["session"]["id"], json!("ob-abc123"));
        assert_eq!(json["session"]["decision"]["decision"], json!("approved"));
        assert_eq!(serde_json::from_value::<Event>(json).unwrap(), event);
    }

    #[test]
    fn pruned_event_names_the_session_that_was_deleted() {
        let event = Event::Pruned {
            id: session_id("ob-abc123"),
        };
        let json = serde_json::to_value(&event).unwrap();
        assert_eq!(json, json!({"type": "pruned", "id": "ob-abc123"}));
        assert_eq!(serde_json::from_value::<Event>(json).unwrap(), event);
    }

    #[test]
    fn mark_carries_whether_the_session_is_now_read() {
        for read in [true, false] {
            assert_eq!(
                serde_json::to_value(Request::Mark {
                    id: session_id("ob-abc123"),
                    read,
                })
                .unwrap(),
                json!({"type": "mark", "id": "ob-abc123", "read": read})
            );
        }
        assert_eq!(
            serde_json::to_value(Response::Marked).unwrap(),
            json!({"type": "marked"})
        );
    }

    #[test]
    fn marked_event_carries_the_summary_with_when_it_was_read() {
        let session = read_at(
            summary(
                "ob-abc123",
                "2026-11-29T10:00:00Z",
                annotate_filing("Spec", "/repo"),
            ),
            "2026-11-29T11:00:00Z",
        );
        let event = Event::Marked { session };
        let json = serde_json::to_value(&event).unwrap();
        assert_eq!(
            json,
            json!({
                "type": "marked",
                "session": {
                    "id": "ob-abc123",
                    "created_at": "2026-11-29T10:00:00Z",
                    "title": "Spec",
                    "group": "/repo",
                    "kind": "annotate",
                    "path": "/repo/doc.md",
                    "read_at": "2026-11-29T11:00:00Z",
                },
            })
        );
        assert_eq!(serde_json::from_value::<Event>(json).unwrap(), event);
    }

    #[test]
    fn create_with_empty_title_is_rejected_on_the_wire() {
        let line = r#"{"type":"create","title":"","group":"/r","kind":"annotate","path":"/r/a.md","snapshot":""}"#;
        assert!(serde_json::from_str::<Request>(line).is_err());
    }
}
