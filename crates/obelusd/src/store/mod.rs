use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use obelus_protocol::{
    Decision, NewSession, Ruling, Session, SessionId, SessionMetadata, SessionSummary, Subject,
};

mod decision_record;
mod records;
mod staging;

use crate::owner_only_dir::create_owner_only_dir;
use decision_record::DecisionRecord;
use records::SessionRecord;
use staging::{StagedFile, write_directory_atomically, write_new_file_atomically};

const SESSIONS_DIR_NAME: &str = "sessions";
const RECORD_FILE_NAME: &str = "session.json";
const DECISION_FILE_NAME: &str = "decision.json";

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

#[cfg(any(test, feature = "test-support"))]
pub fn read_stored_decision(root: &Path, id: &SessionId) -> io::Result<Decision> {
    let json = fs::read(session_dir(root, id).join(DECISION_FILE_NAME))?;
    let record = DecisionRecord::try_from(json.as_slice())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Decision::try_from(record).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

pub struct Store {
    root: PathBuf,
    index: BTreeMap<SessionId, IndexedSession>,
}

struct IndexedSession {
    metadata: SessionMetadata,
    decision: Option<Decision>,
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("unknown session {0}")]
    UnknownSession(SessionId),
    #[error("session {0} is already decided")]
    AlreadyDecided(SessionId),
    #[error(transparent)]
    Storage(#[from] io::Error),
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
        self.index.insert(
            metadata.id.clone(),
            IndexedSession {
                metadata: metadata.clone(),
                decision: None,
            },
        );
        Ok(metadata)
    }

    pub fn get(&self, id: &SessionId) -> Result<Session, StoreError> {
        let metadata = &self.indexed(id)?.metadata;
        let snapshot = fs::read_to_string(
            self.session_dir(id)
                .join(snapshot_file_name(&metadata.filing.subject)),
        )?;
        Ok(Session {
            summary: summarize(metadata),
            snapshot,
        })
    }

    pub fn decide(
        &mut self,
        id: &SessionId,
        ruling: Ruling,
        decided_at: Timestamp,
    ) -> Result<Decision, StoreError> {
        let session_dir = self.session_dir(id);
        let indexed = self.indexed_mut(id)?;
        if indexed.decision.is_some() {
            return Err(StoreError::AlreadyDecided(id.clone()));
        }
        let decision = Decision { ruling, decided_at };
        let record_json = DecisionRecord::from(&decision)
            .to_json()
            .map_err(io::Error::other)?;
        write_new_file_atomically(&session_dir.join(DECISION_FILE_NAME), &record_json)?;
        indexed.decision = Some(decision.clone());
        Ok(decision)
    }

    pub fn decision(&self, id: &SessionId) -> Result<Option<&Decision>, StoreError> {
        Ok(self.indexed(id)?.decision.as_ref())
    }

    fn indexed(&self, id: &SessionId) -> Result<&IndexedSession, StoreError> {
        self.index
            .get(id)
            .ok_or_else(|| StoreError::UnknownSession(id.clone()))
    }

    fn indexed_mut(&mut self, id: &SessionId) -> Result<&mut IndexedSession, StoreError> {
        self.index
            .get_mut(id)
            .ok_or_else(|| StoreError::UnknownSession(id.clone()))
    }

    pub fn list(&self) -> Vec<SessionSummary> {
        let mut summaries: Vec<_> = self
            .index
            .values()
            .map(|indexed| summarize(&indexed.metadata))
            .collect();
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
        MARKDOWN_SNAPSHOT, PATCH_SNAPSHOT, annotate_decision, annotate_session, review_decision,
        review_session, session_id,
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
        assert_eq!(store.get(&metadata.id).unwrap().snapshot, PATCH_SNAPSHOT);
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

        let session = store.get(&metadata.id).unwrap();

        assert_eq!(session.summary.metadata, metadata);
        assert_eq!(session.snapshot, MARKDOWN_SNAPSHOT);
    }

    #[test]
    fn get_of_an_unknown_id_is_an_unknown_session() {
        let root = tempfile::tempdir().unwrap();
        let store = Store::open(root.path()).unwrap();
        let unknown = session_id("ob-zzzzzz");

        assert!(matches!(
            store.get(&unknown),
            Err(StoreError::UnknownSession(id)) if id == unknown
        ));
    }

    fn filed(store: &mut Store) -> SessionId {
        store
            .create(
                annotate_session("Spec", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap()
            .id
    }

    #[test]
    fn a_filed_session_is_pending_until_decided() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Store::open(root.path()).unwrap();
        let id = filed(&mut store);

        assert_eq!(store.decision(&id).unwrap(), None);
    }

    #[test]
    fn decide_writes_the_decision_beside_the_session_and_answers_with_it() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Store::open(root.path()).unwrap();
        let id = filed(&mut store);
        let expected = review_decision("2026-11-29T12:00:00Z");

        let decision = store
            .decide(&id, expected.ruling.clone(), expected.decided_at)
            .unwrap();

        assert_eq!(decision, expected);
        assert_eq!(store.decision(&id).unwrap(), Some(&expected));
        assert_eq!(read_stored_decision(root.path(), &id).unwrap(), expected);
    }

    #[test]
    fn a_second_decision_is_refused_and_the_first_stands() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Store::open(root.path()).unwrap();
        let id = filed(&mut store);
        let first = review_decision("2026-11-29T12:00:00Z");
        store
            .decide(&id, first.ruling.clone(), first.decided_at)
            .unwrap();
        let second = annotate_decision("2026-11-29T13:00:00Z");

        let refused = store.decide(&id, second.ruling, second.decided_at);

        assert!(
            matches!(&refused, Err(StoreError::AlreadyDecided(refused_id)) if *refused_id == id),
            "{refused:?}"
        );
        assert_eq!(store.decision(&id).unwrap(), Some(&first));
        assert_eq!(read_stored_decision(root.path(), &id).unwrap(), first);
    }

    #[test]
    fn deciding_or_asking_after_an_unknown_session_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Store::open(root.path()).unwrap();
        let unknown = session_id("ob-zzzzzz");
        let decision = review_decision("2026-11-29T12:00:00Z");

        let decided = store.decide(&unknown, decision.ruling, decision.decided_at);

        assert!(
            matches!(decided, Err(StoreError::UnknownSession(_))),
            "{decided:?}"
        );
        assert!(store.decision(&unknown).is_err());
        assert!(!session_dir(root.path(), &unknown).exists());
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
