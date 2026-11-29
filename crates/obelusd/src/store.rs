use std::collections::BTreeMap;
use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use obelus_protocol::{NewSession, Session, SessionId, SessionMetadata, SessionSummary, Subject};

use crate::staged_directory::{StagedFile, write_directory_atomically};

const OWNER_ONLY_DIR_MODE: u32 = 0o700;
const SESSIONS_DIR_NAME: &str = "sessions";
const METADATA_FILE_NAME: &str = "session.json";

fn snapshot_file_name(subject: &Subject) -> &'static str {
    match subject {
        Subject::Annotate { .. } => "content.md",
    }
}

pub struct Store {
    sessions_dir: PathBuf,
    index: BTreeMap<SessionId, SessionMetadata>,
}

impl Store {
    pub fn open(root: &Path) -> io::Result<Self> {
        let sessions_dir = root.join(SESSIONS_DIR_NAME);
        DirBuilder::new()
            .recursive(true)
            .mode(OWNER_ONLY_DIR_MODE)
            .create(&sessions_dir)?;
        Ok(Self {
            sessions_dir,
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
        let metadata_json = serde_json::to_vec_pretty(&metadata).map_err(io::Error::other)?;
        write_directory_atomically(
            &self.session_dir(&metadata.id),
            &[
                StagedFile {
                    name: snapshot_file_name(&metadata.filing.subject),
                    contents: new_session.snapshot.as_bytes(),
                },
                StagedFile {
                    name: METADATA_FILE_NAME,
                    contents: &metadata_json,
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
        self.sessions_dir.join(id.as_str())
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
    use std::os::unix::fs::PermissionsExt;

    use obelus_protocol::{Filing, Title};

    use super::*;

    fn new_session(title: &str, snapshot: &str) -> NewSession {
        NewSession {
            filing: Filing {
                title: Title::try_from(title.to_owned()).unwrap(),
                group: PathBuf::from("/repo"),
                subject: Subject::Annotate {
                    path: PathBuf::from("/repo/doc.md"),
                },
            },
            snapshot: snapshot.to_owned(),
        }
    }

    fn at(timestamp: &str) -> Timestamp {
        timestamp.parse().unwrap()
    }

    #[test]
    fn create_writes_metadata_and_content_into_the_session_directory() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Store::open(root.path()).unwrap();

        let metadata = store
            .create(new_session("Spec", "# Doc\n"), at("2026-11-29T10:00:00Z"))
            .unwrap();

        let dir = root.path().join("sessions").join(metadata.id.as_str());
        let on_disk: SessionMetadata =
            serde_json::from_slice(&fs::read(dir.join("session.json")).unwrap()).unwrap();
        assert_eq!(on_disk, metadata);
        assert_eq!(
            fs::read_to_string(dir.join("content.md")).unwrap(),
            "# Doc\n"
        );
    }

    #[test]
    fn get_returns_the_snapshot_that_was_filed() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Store::open(root.path()).unwrap();
        let metadata = store
            .create(new_session("Spec", "# Doc\n"), at("2026-11-29T10:00:00Z"))
            .unwrap();

        let session = store.get(&metadata.id).unwrap().unwrap();

        assert_eq!(session.summary.metadata, metadata);
        assert_eq!(session.snapshot, "# Doc\n");
    }

    #[test]
    fn get_of_an_unknown_id_is_none() {
        let root = tempfile::tempdir().unwrap();
        let store = Store::open(root.path()).unwrap();
        let unknown = SessionId::try_from("ob-zzzzzz".to_owned()).unwrap();

        assert_eq!(store.get(&unknown).unwrap(), None);
    }

    #[test]
    fn list_is_newest_first_with_distinct_ids() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Store::open(root.path()).unwrap();
        let older = store
            .create(new_session("Older", ""), at("2026-11-29T10:00:00Z"))
            .unwrap();
        let newer = store
            .create(new_session("Newer", ""), at("2026-11-29T11:00:00Z"))
            .unwrap();

        assert_ne!(older.id, newer.id);
        assert_eq!(store.list(), [summarize(&newer), summarize(&older)]);
    }

    #[test]
    fn a_new_store_is_readable_only_by_its_owner() {
        let parent = tempfile::tempdir().unwrap();
        let root = parent.path().join("obelus");

        Store::open(&root).unwrap();

        for dir in [&root, &root.join("sessions")] {
            let mode = fs::metadata(dir).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700, "{}", dir.display());
        }
    }
}
