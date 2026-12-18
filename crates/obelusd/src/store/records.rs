use std::path::PathBuf;

use jiff::Timestamp;
use obelus_protocol::{
    Filing, InvalidSessionId, InvalidTitle, SessionId, SessionMetadata, Subject, Title,
};
use serde::{Deserialize, Serialize};

const SESSION_RECORD_FORMAT_VERSION: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum UnreadableSessionRecord {
    #[error("malformed session record: {0}")]
    Malformed(#[from] serde_json::Error),
    #[error("unknown session record format version {0}")]
    UnknownFormatVersion(u32),
}

#[derive(Debug, thiserror::Error)]
pub enum InvalidSessionRecord {
    #[error("session record has an invalid id: {0}")]
    InvalidId(#[from] InvalidSessionId),
    #[error("session record has an invalid title: {0}")]
    InvalidTitle(#[from] InvalidTitle),
}

#[derive(Deserialize)]
struct FormatVersion {
    format_version: u32,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct SessionRecord {
    format_version: u32,
    id: String,
    created_at: Timestamp,
    title: String,
    group: PathBuf,
    subject: SubjectRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecordedSession {
    pub metadata: SessionMetadata,
    pub read_at: Option<Timestamp>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum SubjectRecord {
    Annotate { path: PathBuf },
    Review,
}

impl SessionRecord {
    pub fn to_json(&self) -> serde_json::Result<Vec<u8>> {
        serde_json::to_vec_pretty(self)
    }
}

impl TryFrom<&[u8]> for SessionRecord {
    type Error = UnreadableSessionRecord;

    fn try_from(json: &[u8]) -> Result<Self, Self::Error> {
        let FormatVersion { format_version } = serde_json::from_slice(json)?;
        if format_version != SESSION_RECORD_FORMAT_VERSION {
            return Err(UnreadableSessionRecord::UnknownFormatVersion(
                format_version,
            ));
        }
        Ok(serde_json::from_slice(json)?)
    }
}

impl From<&RecordedSession> for SessionRecord {
    fn from(recorded: &RecordedSession) -> Self {
        let RecordedSession { metadata, read_at } = recorded;
        Self {
            format_version: SESSION_RECORD_FORMAT_VERSION,
            id: metadata.id.as_str().to_owned(),
            created_at: metadata.created_at,
            title: metadata.filing.title.as_str().to_owned(),
            group: metadata.filing.group.clone(),
            subject: SubjectRecord::from(&metadata.filing.subject),
            read_at: *read_at,
        }
    }
}

impl TryFrom<SessionRecord> for RecordedSession {
    type Error = InvalidSessionRecord;

    fn try_from(record: SessionRecord) -> Result<Self, Self::Error> {
        Ok(Self {
            metadata: SessionMetadata {
                id: SessionId::try_from(record.id)?,
                created_at: record.created_at,
                filing: Filing {
                    title: Title::try_from(record.title)?,
                    group: record.group,
                    subject: record.subject.into(),
                },
            },
            read_at: record.read_at,
        })
    }
}

impl From<&Subject> for SubjectRecord {
    fn from(subject: &Subject) -> Self {
        match subject {
            Subject::Annotate { path } => Self::Annotate { path: path.clone() },
            Subject::Review => Self::Review,
        }
    }
}

impl From<SubjectRecord> for Subject {
    fn from(record: SubjectRecord) -> Self {
        match record {
            SubjectRecord::Annotate { path } => Self::Annotate { path },
            SubjectRecord::Review => Self::Review,
        }
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support;

    use super::*;

    const GOLDEN_RECORD: &str = r#"{
  "format_version": 1,
  "id": "ob-abc123",
  "created_at": "2026-11-29T10:00:00.123456789Z",
  "title": "Spec",
  "group": "/repo",
  "subject": {
    "kind": "annotate",
    "path": "/repo/doc.md"
  }
}"#;

    fn metadata() -> SessionMetadata {
        test_support::metadata(
            "ob-abc123",
            "2026-11-29T10:00:00.123456789Z",
            test_support::annotate_filing("Spec", "/repo"),
        )
    }

    fn unread(metadata: SessionMetadata) -> RecordedSession {
        RecordedSession {
            metadata,
            read_at: None,
        }
    }

    fn golden_with(field: &str, value: &str) -> String {
        let mut record: serde_json::Value = serde_json::from_str(GOLDEN_RECORD).unwrap();
        record[field] = serde_json::from_str(value).unwrap();
        record.to_string()
    }

    fn decode(json: &str) -> Result<SessionRecord, UnreadableSessionRecord> {
        SessionRecord::try_from(json.as_bytes())
    }

    #[test]
    fn encodes_a_session_as_the_pinned_on_disk_json() {
        let encoded = SessionRecord::from(&unread(metadata())).to_json().unwrap();

        assert_eq!(String::from_utf8(encoded).unwrap(), GOLDEN_RECORD);
    }

    #[test]
    fn decodes_the_pinned_on_disk_json_back_into_the_session() {
        let record = decode(GOLDEN_RECORD).unwrap();

        assert_eq!(record, SessionRecord::from(&unread(metadata())));
        assert_eq!(
            RecordedSession::try_from(record).unwrap(),
            RecordedSession {
                metadata: metadata(),
                read_at: None,
            }
        );
    }

    #[test]
    fn rejects_a_format_version_it_does_not_know() {
        let error = decode(&golden_with("format_version", "2")).unwrap_err();

        assert!(
            matches!(error, UnreadableSessionRecord::UnknownFormatVersion(2)),
            "{error:?}"
        );
    }

    #[test]
    fn rejects_an_unknown_format_version_even_when_the_rest_no_longer_parses() {
        let error = decode(r#"{"format_version": 2, "shape": "entirely different"}"#).unwrap_err();

        assert!(
            matches!(error, UnreadableSessionRecord::UnknownFormatVersion(2)),
            "{error:?}"
        );
    }

    #[test]
    fn rejects_a_record_without_a_format_version() {
        let mut unversioned: serde_json::Value = serde_json::from_str(GOLDEN_RECORD).unwrap();
        unversioned
            .as_object_mut()
            .unwrap()
            .remove("format_version");

        let error = decode(&unversioned.to_string()).unwrap_err();

        assert!(
            matches!(error, UnreadableSessionRecord::Malformed(_)),
            "{error:?}"
        );
    }

    #[test]
    fn a_record_whose_id_is_not_a_session_id_is_not_a_session() {
        let record = decode(&golden_with("id", r#""not-an-id""#)).unwrap();

        let error = RecordedSession::try_from(record).unwrap_err();

        assert!(
            matches!(error, InvalidSessionRecord::InvalidId(_)),
            "{error:?}"
        );
    }

    #[test]
    fn a_record_with_a_blank_title_is_not_a_session() {
        let record = decode(&golden_with("title", r#""  ""#)).unwrap();

        let error = RecordedSession::try_from(record).unwrap_err();

        assert!(
            matches!(error, InvalidSessionRecord::InvalidTitle(_)),
            "{error:?}"
        );
    }

    #[test]
    fn a_review_record_round_trips_with_a_bare_kind() {
        let review = test_support::metadata(
            "ob-abc123",
            "2026-11-29T10:00:00Z",
            test_support::review_filing("Diff", "/repo"),
        );
        let encoded = SessionRecord::from(&unread(review.clone()))
            .to_json()
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&encoded).unwrap();

        assert_eq!(json["subject"], serde_json::json!({ "kind": "review" }));
        let decoded = SessionRecord::try_from(encoded.as_slice()).unwrap();
        assert_eq!(RecordedSession::try_from(decoded).unwrap().metadata, review);
    }

    #[test]
    fn a_read_record_round_trips_when_it_was_read() {
        let read_at: Timestamp = "2026-11-29T11:00:00Z".parse().unwrap();
        let encoded = SessionRecord::from(&RecordedSession {
            metadata: metadata(),
            read_at: Some(read_at),
        })
        .to_json()
        .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&encoded).unwrap();

        assert_eq!(json["format_version"], serde_json::json!(1));
        assert_eq!(json["read_at"], serde_json::json!("2026-11-29T11:00:00Z"));
        let decoded = SessionRecord::try_from(encoded.as_slice()).unwrap();
        assert_eq!(
            RecordedSession::try_from(decoded).unwrap(),
            RecordedSession {
                metadata: metadata(),
                read_at: Some(read_at),
            }
        );
    }

    #[test]
    fn a_record_whose_read_at_is_not_a_timestamp_is_malformed() {
        let error = decode(&golden_with("read_at", r#""yesterday""#)).unwrap_err();

        assert!(
            matches!(error, UnreadableSessionRecord::Malformed(_)),
            "{error:?}"
        );
    }
}
