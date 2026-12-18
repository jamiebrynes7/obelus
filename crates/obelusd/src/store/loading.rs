use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use obelus_protocol::{Decision, DiffStat, SessionId, Subject};

use super::attachment_manifest::{
    AttachmentManifest, StoredAttachment, UnreadableAttachmentManifest,
};
use super::decision_record::{DecisionRecord, InvalidDecisionRecord, UnreadableDecisionRecord};
use super::records::{
    InvalidSessionRecord, RecordedSession, SessionRecord, UnreadableSessionRecord,
};
use super::{
    ATTACHMENT_MANIFEST_FILE_NAME, DECISION_FILE_NAME, RECORD_FILE_NAME, snapshot_file_name,
};

#[derive(Debug, thiserror::Error)]
pub enum CorruptSession {
    #[error("failed to read {file}: {source}")]
    Io {
        file: &'static str,
        #[source]
        source: io::Error,
    },
    #[error(transparent)]
    UnreadableSessionRecord(#[from] UnreadableSessionRecord),
    #[error(transparent)]
    InvalidSessionRecord(#[from] InvalidSessionRecord),
    #[error(transparent)]
    UnreadableDecisionRecord(#[from] UnreadableDecisionRecord),
    #[error(transparent)]
    InvalidDecisionRecord(#[from] InvalidDecisionRecord),
    #[error("snapshot {file} is missing or not a file")]
    MissingSnapshot { file: &'static str },
    #[error(transparent)]
    UnreadableAttachmentManifest(#[from] UnreadableAttachmentManifest),
    #[error("attachment {name:?} is stored as {}, which is missing or not a file", .file.display())]
    MissingAttachment { name: String, file: PathBuf },
    #[error("session record names {recorded} but is stored under {stored_under}")]
    MisplacedSessionRecord {
        recorded: SessionId,
        stored_under: SessionId,
    },
}

pub fn read_recorded_session(
    session_dir: &Path,
    stored_under: &SessionId,
) -> Result<RecordedSession, CorruptSession> {
    let json =
        fs::read(session_dir.join(RECORD_FILE_NAME)).map_err(|source| CorruptSession::Io {
            file: RECORD_FILE_NAME,
            source,
        })?;
    let recorded = RecordedSession::try_from(SessionRecord::try_from(json.as_slice())?)?;
    if recorded.metadata.id != *stored_under {
        return Err(CorruptSession::MisplacedSessionRecord {
            recorded: recorded.metadata.id,
            stored_under: stored_under.clone(),
        });
    }
    Ok(recorded)
}

pub fn read_decision(session_dir: &Path) -> Result<Option<Decision>, CorruptSession> {
    let json = match fs::read(session_dir.join(DECISION_FILE_NAME)) {
        Ok(json) => json,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(CorruptSession::Io {
                file: DECISION_FILE_NAME,
                source,
            });
        }
    };
    Ok(Some(Decision::try_from(DecisionRecord::try_from(
        json.as_slice(),
    )?)?))
}

pub fn read_attachments(
    session_dir: &Path,
) -> Result<BTreeMap<String, StoredAttachment>, CorruptSession> {
    let json = match fs::read(session_dir.join(ATTACHMENT_MANIFEST_FILE_NAME)) {
        Ok(json) => json,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(source) => {
            return Err(CorruptSession::Io {
                file: ATTACHMENT_MANIFEST_FILE_NAME,
                source,
            });
        }
    };
    let attachments = AttachmentManifest::try_from(json.as_slice())?.into_attachments()?;
    for (name, stored) in &attachments {
        let file = stored.relative_path();
        let present =
            fs::metadata(session_dir.join(&file)).is_ok_and(|metadata| metadata.is_file());
        if !present {
            return Err(CorruptSession::MissingAttachment {
                name: name.clone(),
                file,
            });
        }
    }
    Ok(attachments)
}

pub fn read_diff_stat(session_dir: &Path, subject: &Subject) -> Option<DiffStat> {
    if let Subject::Annotate { .. } = subject {
        return None;
    }
    let snapshot = session_dir.join(snapshot_file_name(subject));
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

pub fn ensure_snapshot_present(
    session_dir: &Path,
    subject: &Subject,
) -> Result<(), CorruptSession> {
    let file = snapshot_file_name(subject);
    match fs::metadata(session_dir.join(file)) {
        Ok(metadata) if metadata.is_file() => Ok(()),
        Ok(_) => Err(CorruptSession::MissingSnapshot { file }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Err(CorruptSession::MissingSnapshot { file })
        }
        Err(source) => Err(CorruptSession::Io { file, source }),
    }
}
