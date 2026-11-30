use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use obelus_protocol::{NewSession, Session, SessionId, SessionMetadata, SessionSummary, Subject};

mod records;
mod staged_directory;

use crate::owner_only_dir::create_owner_only_dir;
use records::SessionRecord;
use staged_directory::{StagedFile, write_directory_atomically};

const SESSIONS_DIR_NAME: &str = "sessions";
const RECORD_FILE_NAME: &str = "session.json";

fn snapshot_file_name(subject: &Subject) -> &'static str {
    match subject {
        Subject::Annotate { .. } => "content.md",
        Subject::Review => "snapshot.patch",
    }
}

pub fn sessions_dir(root: &Path) -> PathBuf {
    root.join(SESSIONS_DIR_NAME)
}

pub fn session_dir(root: &Path, id: &SessionId) -> PathBuf {
    sessions_dir(root).join(id.as_str())
}

#[cfg(any(test, feature = "test-support"))]
pub fn read_stored_session_metadata(root: &Path, id: &SessionId) -> io::Result<SessionMetadata> {
    let json = fs::read(session_dir(root, id).join(RECORD_FILE_NAME))?;
    let record = SessionRecord::try_from(json.as_slice())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    SessionMetadata::try_from(record)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

pub struct Store {
    root: PathBuf,
    index: BTreeMap<SessionId, SessionMetadata>,
}

impl Store {
    pub fn open(root: &Path) -> io::Result<Self> {
        create_owner_only_dir(&sessions_dir(root))?;
        Ok(Self {
            root: root.to_path_buf(),
            index: BTreeMap::new(),
        })
    }

    pub fn create(
        &mut self,
        new_session: NewSession,
        created_at: Timestamp,
    ) -> io::Result<SessionMetadata> {
        let metadata = SessionMetadata {
            id: self.unused_id()?,
            created_at,
            filing: new_session.filing,
        };
        let record_json = SessionRecord::from(&metadata)
            .to_json()
            .map_err(io::Error::other)?;
        write_directory_atomically(
            &self.session_dir(&metadata.id),
            &[
                StagedFile {
                    name: snapshot_file_name(&metadata.filing.subject),
                    contents: new_session.snapshot.as_bytes(),
                },
                StagedFile {
                    name: RECORD_FILE_NAME,
                    contents: &record_json,
                },
            ],
        )?;
        self.index.insert(metadata.id.clone(), metadata.clone());
        Ok(metadata)
    }

    pub fn get(&self, id: &SessionId) -> io::Result<Option<Session>> {
        let Some(metadata) = self.index.get(id) else {
            return Ok(None);
        };
        let snapshot = fs::read_to_string(
            self.session_dir(id)
                .join(snapshot_file_name(&metadata.filing.subject)),
        )?;
        Ok(Some(Session {
            summary: summarize(metadata),
            snapshot,
        }))
    }

    pub fn list(&self) -> Vec<SessionSummary> {
        let mut summaries: Vec<_> = self.index.values().map(summarize).collect();
        summaries.sort_by(|a, b| {
            b.metadata
                .created_at
                .cmp(&a.metadata.created_at)
                .then_with(|| a.metadata.id.cmp(&b.metadata.id))
        });
        summaries
    }

    fn session_dir(&self, id: &SessionId) -> PathBuf {
        session_dir(&self.root, id)
    }

    fn unused_id(&self) -> io::Result<SessionId> {
        loop {
            let mut bytes = [0; SessionId::RANDOM_BYTES];
            getrandom::fill(&mut bytes).map_err(io::Error::other)?;
            let id = SessionId::from_random_bytes(bytes);
            if !self.index.contains_key(&id) && !self.session_dir(&id).exists() {
                return Ok(id);
            }
        }
    }
}

fn summarize(metadata: &SessionMetadata) -> SessionSummary {
    SessionSummary {
        metadata: metadata.clone(),
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::{
        MARKDOWN_SNAPSHOT, PATCH_SNAPSHOT, annotate_session, review_session, session_id,
    };

    use super::*;

    fn at(timestamp: &str) -> Timestamp {
        timestamp.parse().unwrap()
    }

    #[test]
    fn create_writes_metadata_and_content_into_the_session_directory() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Store::open(root.path()).unwrap();

        let metadata = store
            .create(
                annotate_session("Spec", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap();

        let dir = root.path().join("sessions").join(metadata.id.as_str());
        let record =
            SessionRecord::try_from(fs::read(dir.join("session.json")).unwrap().as_slice())
                .unwrap();
        let on_disk = SessionMetadata::try_from(record).unwrap();
        assert_eq!(on_disk, metadata);
        assert_eq!(
            fs::read_to_string(dir.join("content.md")).unwrap(),
            MARKDOWN_SNAPSHOT
        );
    }

    #[test]
    fn create_writes_a_review_snapshot_as_a_patch() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Store::open(root.path()).unwrap();

        let metadata = store
            .create(review_session("Diff", "/repo"), at("2026-11-29T10:00:00Z"))
            .unwrap();

        let dir = root.path().join("sessions").join(metadata.id.as_str());
        assert_eq!(
            fs::read_to_string(dir.join("snapshot.patch")).unwrap(),
            PATCH_SNAPSHOT
        );
        assert!(!dir.join("content.md").exists());
        assert_eq!(
            store.get(&metadata.id).unwrap().unwrap().snapshot,
            PATCH_SNAPSHOT
        );
    }

    #[test]
    fn get_returns_the_snapshot_that_was_filed() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Store::open(root.path()).unwrap();
        let metadata = store
            .create(
                annotate_session("Spec", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap();

        let session = store.get(&metadata.id).unwrap().unwrap();

        assert_eq!(session.summary.metadata, metadata);
        assert_eq!(session.snapshot, MARKDOWN_SNAPSHOT);
    }

    #[test]
    fn get_of_an_unknown_id_is_none() {
        let root = tempfile::tempdir().unwrap();
        let store = Store::open(root.path()).unwrap();
        let unknown = session_id("ob-zzzzzz");

        assert_eq!(store.get(&unknown).unwrap(), None);
    }

    #[test]
    fn list_is_newest_first_with_distinct_ids() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Store::open(root.path()).unwrap();
        let older = store
            .create(
                annotate_session("Older", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap();
        let newer = store
            .create(
                annotate_session("Newer", "/repo"),
                at("2026-11-29T11:00:00Z"),
            )
            .unwrap();

        assert_ne!(older.id, newer.id);
        assert_eq!(store.list(), [summarize(&newer), summarize(&older)]);
    }
}
