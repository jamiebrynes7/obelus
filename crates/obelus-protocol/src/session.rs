use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::attachment::{Attachment, AttachmentDeclaration};
use crate::decision::Decision;
use crate::diff_stat::DiffStat;

const SESSION_ID_PREFIX: &str = "ob-";
const SESSION_ID_SUFFIX_LEN: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct SessionId(String);

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "invalid session id {0:?}: expected {prefix} followed by {suffix_len} lowercase letters or digits",
    prefix = SESSION_ID_PREFIX,
    suffix_len = SESSION_ID_SUFFIX_LEN
)]
pub struct InvalidSessionId(String);

impl SessionId {
    pub const RANDOM_BYTES: usize = SESSION_ID_SUFFIX_LEN;

    pub fn from_random_bytes(bytes: [u8; Self::RANDOM_BYTES]) -> Self {
        const ALPHABET: &[u8; 36] = b"abcdefghijklmnopqrstuvwxyz0123456789";
        let suffix: String = bytes
            .iter()
            .map(|byte| char::from(ALPHABET[usize::from(*byte) % ALPHABET.len()]))
            .collect();
        Self(format!("{SESSION_ID_PREFIX}{suffix}"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for SessionId {
    type Error = InvalidSessionId;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let well_formed = value.strip_prefix(SESSION_ID_PREFIX).is_some_and(|suffix| {
            suffix.len() == SESSION_ID_SUFFIX_LEN
                && suffix
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        });
        if well_formed {
            Ok(Self(value))
        } else {
            Err(InvalidSessionId(value))
        }
    }
}

impl FromStr for SessionId {
    type Err = InvalidSessionId;

    fn from_str(id: &str) -> Result<Self, Self::Err> {
        Self::try_from(id.to_owned())
    }
}

impl From<SessionId> for String {
    fn from(id: SessionId) -> Self {
        id.0
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Title(String);

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("title must not be empty")]
pub struct InvalidTitle;

impl Title {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Title {
    type Error = InvalidTitle;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.trim().is_empty() {
            Err(InvalidTitle)
        } else {
            Ok(Self(value))
        }
    }
}

impl FromStr for Title {
    type Err = InvalidTitle;

    fn from_str(title: &str) -> Result<Self, Self::Err> {
        Self::try_from(title.to_owned())
    }
}

impl From<Title> for String {
    fn from(title: Title) -> Self {
        title.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Description(String);

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("a description must not be blank")]
pub struct InvalidDescription;

impl Description {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Description {
    type Error = InvalidDescription;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.trim().is_empty() {
            Err(InvalidDescription)
        } else {
            Ok(Self(value))
        }
    }
}

impl FromStr for Description {
    type Err = InvalidDescription;

    fn from_str(description: &str) -> Result<Self, Self::Err> {
        Self::try_from(description.to_owned())
    }
}

impl From<Description> for String {
    fn from(description: Description) -> Self {
        description.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Subject {
    Annotate { path: PathBuf },
    Review,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filing {
    pub title: Title,
    pub group: PathBuf,
    #[serde(flatten)]
    pub subject: Subject,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewSession {
    #[serde(flatten)]
    pub filing: Filing,
    pub snapshot: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Description>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<AttachmentDeclaration>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum UnfileableSession {
    #[error("only a review carries a description")]
    DescriptionOutsideReview,
    #[error("a review carries no attachments")]
    AttachmentsOnReview,
}

impl NewSession {
    pub fn validate(&self) -> Result<(), UnfileableSession> {
        let is_review = self.filing.subject == Subject::Review;
        if self.description.is_some() && !is_review {
            return Err(UnfileableSession::DescriptionOutsideReview);
        }
        if !self.attachments.is_empty() && is_review {
            return Err(UnfileableSession::AttachmentsOnReview);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionMetadata {
    pub id: SessionId,
    pub created_at: Timestamp,
    #[serde(flatten)]
    pub filing: Filing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSummary {
    #[serde(flatten)]
    pub metadata: SessionMetadata,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff_stat: Option<DiffStat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<Decision>,
}

impl SessionSummary {
    pub fn is_pending(&self) -> bool {
        self.decision.is_none()
    }

    pub fn is_read(&self) -> bool {
        self.read_at.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    #[serde(flatten)]
    pub summary: SessionSummary,
    pub snapshot: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Description>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<Attachment>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{
        annotate_decision, annotate_filing, annotate_session, decided, read_at, review_filing,
        review_session, summary,
    };
    use crate::{AttachmentDeclaration, AttachmentKind};

    fn with_description(new_session: NewSession, description: &str) -> NewSession {
        NewSession {
            description: Some(description.parse().unwrap()),
            ..new_session
        }
    }

    fn with_an_image(new_session: NewSession) -> NewSession {
        NewSession {
            attachments: vec![AttachmentDeclaration {
                name: "a.png".to_owned(),
                kind: AttachmentKind::Image,
            }],
            ..new_session
        }
    }

    #[test]
    fn a_plain_review_or_document_is_fileable() {
        assert_eq!(review_session("Change", "/repo").validate(), Ok(()));
        assert_eq!(annotate_session("Spec", "/repo").validate(), Ok(()));
        assert_eq!(
            with_description(review_session("Change", "/repo"), "why").validate(),
            Ok(())
        );
        assert_eq!(
            with_an_image(annotate_session("Spec", "/repo")).validate(),
            Ok(())
        );
    }

    #[test]
    fn only_a_review_carries_a_description_and_only_a_document_carries_attachments() {
        assert_eq!(
            with_description(annotate_session("Spec", "/repo"), "why").validate(),
            Err(UnfileableSession::DescriptionOutsideReview)
        );
        assert_eq!(
            with_an_image(review_session("Change", "/repo")).validate(),
            Err(UnfileableSession::AttachmentsOnReview)
        );
    }

    #[test]
    fn a_description_must_not_be_blank_even_on_the_wire() {
        assert_eq!(
            Description::try_from(" \n\t".to_owned()),
            Err(InvalidDescription)
        );
        assert!(serde_json::from_str::<Description>(r#"" \n""#).is_err());
        assert_eq!(
            Description::try_from("why".to_owned()).map(String::from),
            Ok("why".to_owned())
        );
    }

    #[test]
    fn session_id_accepts_prefix_and_six_lowercase_alphanumerics() {
        assert!(SessionId::try_from("ob-k3f9q2".to_owned()).is_ok());
    }

    #[test]
    fn session_id_rejects_anything_that_could_escape_the_sessions_directory() {
        for candidate in [
            "../../etc",
            "ob-../../",
            "ob-k3f9q",
            "ob-K3F9Q2",
            "ob-k3f9q2/",
            "",
        ] {
            assert_eq!(
                SessionId::try_from(candidate.to_owned()),
                Err(InvalidSessionId(candidate.to_owned())),
                "{candidate:?}"
            );
        }
    }

    #[test]
    fn session_id_from_any_random_bytes_is_well_formed() {
        for bytes in [[0; 6], [35; 6], [255; 6], [7, 40, 99, 200, 1, 36]] {
            let id = SessionId::from_random_bytes(bytes);
            assert_eq!(SessionId::try_from(id.to_string()), Ok(id));
        }
    }

    #[test]
    fn session_id_rejected_when_deserialized_from_malformed_json() {
        assert!(serde_json::from_str::<SessionId>("\"../x\"").is_err());
    }

    #[test]
    fn title_rejects_empty_and_whitespace_only() {
        assert_eq!(Title::try_from(String::new()), Err(InvalidTitle));
        assert_eq!(Title::try_from(" \t\n".to_owned()), Err(InvalidTitle));
        assert!(serde_json::from_str::<Title>("\"\"").is_err());
    }

    #[test]
    fn summary_serializes_filing_and_subject_fields_alongside_metadata() {
        let filed = summary(
            "ob-k3f9q2",
            "2026-11-29T10:00:00Z",
            annotate_filing("Spec", "/repo"),
        );
        let json = serde_json::to_value(&filed).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "id": "ob-k3f9q2",
                "title": "Spec",
                "group": "/repo",
                "created_at": "2026-11-29T10:00:00Z",
                "kind": "annotate",
                "path": "/repo/doc.md",
            })
        );
        assert_eq!(
            serde_json::from_value::<SessionSummary>(json).unwrap(),
            filed
        );
    }

    #[test]
    fn a_review_summary_serializes_its_kind_and_diff_stat() {
        let filed = summary(
            "ob-k3f9q2",
            "2026-11-29T10:00:00Z",
            review_filing("Diff", "/repo"),
        );
        let json = serde_json::to_value(&filed).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "id": "ob-k3f9q2",
                "title": "Diff",
                "group": "/repo",
                "created_at": "2026-11-29T10:00:00Z",
                "kind": "review",
                "diff_stat": {"files": 1, "additions": 1, "deletions": 1},
            })
        );
        assert_eq!(
            serde_json::from_value::<SessionSummary>(json).unwrap(),
            filed
        );
    }

    #[test]
    fn a_decided_summary_carries_its_decision_and_a_pending_one_omits_it() {
        let pending = summary(
            "ob-k3f9q2",
            "2026-11-29T10:00:00Z",
            review_filing("Diff", "/repo"),
        );
        let decided = decided(pending.clone(), annotate_decision("2026-11-29T12:00:00Z"));

        let json = serde_json::to_value(&decided).unwrap();

        assert!(pending.is_pending());
        assert!(!decided.is_pending());
        assert_eq!(
            serde_json::to_value(&pending).unwrap().get("decision"),
            None
        );
        assert_eq!(
            json["decision"],
            serde_json::to_value(annotate_decision("2026-11-29T12:00:00Z")).unwrap()
        );
        assert_eq!(
            serde_json::from_value::<SessionSummary>(json).unwrap(),
            decided
        );
    }

    #[test]
    fn a_read_summary_carries_when_it_was_read_and_an_unread_one_omits_it() {
        let unread = summary(
            "ob-k3f9q2",
            "2026-11-29T10:00:00Z",
            review_filing("Diff", "/repo"),
        );
        let read = read_at(unread.clone(), "2026-11-29T11:00:00Z");

        let json = serde_json::to_value(&read).unwrap();

        assert!(!unread.is_read());
        assert!(read.is_read());
        assert_eq!(serde_json::to_value(&unread).unwrap().get("read_at"), None);
        assert_eq!(json["read_at"], serde_json::json!("2026-11-29T11:00:00Z"));
        assert_eq!(
            serde_json::from_value::<SessionSummary>(json).unwrap(),
            read
        );
    }
}
