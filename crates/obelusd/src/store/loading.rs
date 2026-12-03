use std::fs;
use std::io;
use std::path::Path;

use obelus_protocol::{Decision, DiffStat, SessionId, SessionMetadata, Subject};

use super::decision_record::{DecisionRecord, InvalidDecisionRecord, UnreadableDecisionRecord};
use super::records::{InvalidSessionRecord, SessionRecord, UnreadableSessionRecord};
use super::{DECISION_FILE_NAME, RECORD_FILE_NAME, snapshot_file_name};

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
    #[error("session record names {recorded} but is stored under {stored_under}")]
    MisplacedSessionRecord {
        recorded: SessionId,
        stored_under: SessionId,
    },
}

pub fn read_session_metadata(
    session_dir: &Path,
    stored_under: &SessionId,
) -> Result<SessionMetadata, CorruptSession> {
    let json =
        fs::read(session_dir.join(RECORD_FILE_NAME)).map_err(|source| CorruptSession::Io {
            file: RECORD_FILE_NAME,
            source,
        })?;
    let metadata = SessionMetadata::try_from(SessionRecord::try_from(json.as_slice())?)?;
    if metadata.id != *stored_under {
        return Err(CorruptSession::MisplacedSessionRecord {
            recorded: metadata.id,
            stored_under: stored_under.clone(),
        });
    }
    Ok(metadata)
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
