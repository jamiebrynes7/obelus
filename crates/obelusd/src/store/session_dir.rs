use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use obelus_protocol::{Decision, Description, DiffStat, SessionId, Subject};

use super::attachment_manifest::{AttachmentManifest, MisplacedAttachmentFile, StoredAttachment};
use super::decision_record::{DecisionRecord, InvalidDecisionRecord};
use super::records::{InvalidSessionRecord, RecordedSession, SessionRecord};
use super::versioned_record::{UnreadableRecord, VersionedRecord};

const SESSIONS_DIR_NAME: &str = "sessions";
const RECORD_FILE_NAME: &str = "session.json";
const DECISION_FILE_NAME: &str = "decision.json";
const DESCRIPTION_FILE_NAME: &str = "description.md";
const ATTACHMENT_MANIFEST_FILE_NAME: &str = "attachments.json";
pub const ATTACHMENTS_DIR_NAME: &str = "attachments";

#[derive(Debug, thiserror::Error)]
pub enum CorruptSession {
    #[error("failed to read {file}: {source}")]
    Io {
        file: &'static str,
        #[source]
        source: io::Error,
    },
    #[error(transparent)]
    UnreadableRecord(#[from] UnreadableRecord),
    #[error(transparent)]
    InvalidSessionRecord(#[from] InvalidSessionRecord),
    #[error(transparent)]
    InvalidDecisionRecord(#[from] InvalidDecisionRecord),
    #[error("snapshot {file} is missing or not a file")]
    MissingSnapshot { file: &'static str },
    #[error(transparent)]
    MisplacedAttachmentFile(#[from] MisplacedAttachmentFile),
    #[error("attachment {name:?} is stored as {}, which is missing or not a file", .file.display())]
    MissingAttachment { name: String, file: PathBuf },
    #[error("session record names {recorded} but is stored under {stored_under}")]
    MisplacedSessionRecord {
        recorded: SessionId,
        stored_under: SessionId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionDir(PathBuf);

impl SessionDir {
    pub fn sessions_dir(root: &Path) -> PathBuf {
        root.join(SESSIONS_DIR_NAME)
    }

    pub fn of(root: &Path, id: &SessionId) -> Self {
        Self(Self::sessions_dir(root).join(id.as_str()))
    }

    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn record(&self) -> PathBuf {
        self.0.join(RECORD_FILE_NAME)
    }

    pub fn decision(&self) -> PathBuf {
        self.0.join(DECISION_FILE_NAME)
    }

    pub fn description(&self) -> PathBuf {
        self.0.join(DESCRIPTION_FILE_NAME)
    }

    pub fn attachment_manifest(&self) -> PathBuf {
        self.0.join(ATTACHMENT_MANIFEST_FILE_NAME)
    }

    pub fn attachments(&self) -> PathBuf {
        self.0.join(ATTACHMENTS_DIR_NAME)
    }

    pub fn attachment(&self, file: usize) -> PathBuf {
        self.0.join(Self::relative_attachment(file))
    }

    pub fn relative_attachment(file: usize) -> PathBuf {
        Path::new(ATTACHMENTS_DIR_NAME).join(file.to_string())
    }

    pub fn snapshot(&self, subject: &Subject) -> PathBuf {
        self.0.join(Self::snapshot_file_name(subject))
    }

    fn snapshot_file_name(subject: &Subject) -> &'static str {
        match subject {
            Subject::Annotate { .. } => "content.md",
            Subject::Review => "snapshot.patch",
        }
    }

    pub fn read_recorded_session(
        &self,
        stored_under: &SessionId,
    ) -> Result<RecordedSession, CorruptSession> {
        let json = fs::read(self.record()).map_err(|source| CorruptSession::Io {
            file: RECORD_FILE_NAME,
            source,
        })?;
        let recorded = RecordedSession::try_from(SessionRecord::from_json(&json)?)?;
        if recorded.metadata.id != *stored_under {
            return Err(CorruptSession::MisplacedSessionRecord {
                recorded: recorded.metadata.id,
                stored_under: stored_under.clone(),
            });
        }
        Ok(recorded)
    }

    pub fn read_decision(&self) -> Result<Option<Decision>, CorruptSession> {
        let Some(json) = self.read_if_present(DECISION_FILE_NAME)? else {
            return Ok(None);
        };
        Ok(Some(Decision::try_from(DecisionRecord::from_json(&json)?)?))
    }

    pub fn read_attachments(&self) -> Result<BTreeMap<String, StoredAttachment>, CorruptSession> {
        let Some(json) = self.read_if_present(ATTACHMENT_MANIFEST_FILE_NAME)? else {
            return Ok(BTreeMap::new());
        };
        let attachments = AttachmentManifest::from_json(&json)?.into_attachments()?;
        for (name, stored) in &attachments {
            let present =
                fs::metadata(self.attachment(stored.file)).is_ok_and(|metadata| metadata.is_file());
            if !present {
                return Err(CorruptSession::MissingAttachment {
                    name: name.clone(),
                    file: Self::relative_attachment(stored.file),
                });
            }
        }
        Ok(attachments)
    }

    pub fn read_diff_stat(&self, subject: &Subject) -> Option<DiffStat> {
        if let Subject::Annotate { .. } = subject {
            return None;
        }
        let snapshot = self.snapshot(subject);
        match fs::read_to_string(&snapshot) {
            Ok(patch) => DiffStat::of_patch(&patch),
            Err(error) => {
                tracing::warn!(
                    snapshot = %snapshot.display(),
                    %error,
                    "listing a review without its diff stat: its patch could not be read"
                );
                None
            }
        }
    }

    pub fn ensure_snapshot_present(&self, subject: &Subject) -> Result<(), CorruptSession> {
        let file = Self::snapshot_file_name(subject);
        match fs::metadata(self.snapshot(subject)) {
            Ok(metadata) if metadata.is_file() => Ok(()),
            Ok(_) => Err(CorruptSession::MissingSnapshot { file }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Err(CorruptSession::MissingSnapshot { file })
            }
            Err(source) => Err(CorruptSession::Io { file, source }),
        }
    }

    pub fn read_description(&self, id: &SessionId) -> Option<Description> {
        match fs::read_to_string(self.description()).map(Description::try_from) {
            Ok(Ok(description)) => Some(description),
            Ok(Err(error)) => {
                tracing::warn!(session = %id, %error, "showing a review without its blank description");
                None
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => {
                tracing::warn!(session = %id, %error, "showing a review without its unreadable description");
                None
            }
        }
    }

    fn read_if_present(&self, file: &'static str) -> Result<Option<Vec<u8>>, CorruptSession> {
        match fs::read(self.0.join(file)) {
            Ok(json) => Ok(Some(json)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(CorruptSession::Io { file, source }),
        }
    }
}
