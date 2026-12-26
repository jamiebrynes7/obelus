use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use jiff::Timestamp;
use obelus_protocol::{
    Attachment, AttachmentData, AttachmentDeclaration, AttachmentDetails, AttachmentKind, Decision,
    Description, DiffStat, ErrorCode, MisfittingAnchor, NewSession, Response, Ruling, Session,
    SessionId, SessionMetadata, SessionSummary, UnfileableSession, UnusableAttachment,
};

mod attachment_manifest;
mod decision_record;
mod records;
pub(crate) mod session_dir;
mod staging;
mod versioned_record;

use crate::instance::Instance;
use attachment_manifest::{AttachmentManifest, StoredAttachment};
use decision_record::DecisionRecord;
use obelus_protocol::create_owner_only_dir;
use records::{RecordedSession, SessionRecord};
use session_dir::{CorruptSession, SessionDir};
use staging::{
    StagedDirectory, StrayStaging, discard_stray_staging_in, remove_directory_atomically,
    replace_file_atomically, write_new_file_atomically, write_staged_file,
};
use versioned_record::VersionedRecord;

pub struct Store {
    instance: Arc<Instance>,
    index: BTreeMap<SessionId, IndexedSession>,
    staged: BTreeMap<SessionId, StagedSession>,
}

struct IndexedSession {
    recorded: RecordedSession,
    diff_stat: Option<DiffStat>,
    decision: Option<Decision>,
    attachments: BTreeMap<String, StoredAttachment>,
}

struct StagedSession {
    directory: StagedDirectory,
    metadata: SessionMetadata,
    diff_stat: Option<DiffStat>,
    declared: BTreeMap<String, DeclaredAttachment>,
    attached: BTreeMap<String, StoredAttachment>,
    attaching: BTreeSet<String>,
    discard_when_attaching_ends: bool,
}

#[must_use]
pub struct PreparedAttachment<'a> {
    id: SessionId,
    name: String,
    path: PathBuf,
    stored: StoredAttachment,
    data: &'a AttachmentData,
}

impl PreparedAttachment<'_> {
    pub fn write(self) -> AttachmentWrite {
        AttachmentWrite {
            written: write_staged_file(&self.path, self.data.as_bytes())
                .map(|()| self.stored)
                .map_err(StoreError::from),
            id: self.id,
            name: self.name,
        }
    }
}

#[must_use]
pub struct AttachmentWrite {
    id: SessionId,
    name: String,
    written: Result<StoredAttachment, StoreError>,
}

pub struct CommittedAttachment {
    id: SessionId,
    kind: AttachmentKind,
    session_dir: SessionDir,
    path: PathBuf,
}

impl CommittedAttachment {
    pub fn read(self) -> Result<(AttachmentKind, AttachmentData), StoreError> {
        match fs::read(&self.path) {
            Ok(bytes) => Ok((self.kind, AttachmentData::new(bytes))),
            Err(error)
                if error.kind() == io::ErrorKind::NotFound
                    && !self.session_dir.path().try_exists().unwrap_or(true) =>
            {
                Err(StoreError::UnknownSession(self.id))
            }
            Err(error) => Err(error.into()),
        }
    }

    #[cfg(test)]
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }
}

struct DeclaredAttachment {
    kind: AttachmentKind,
    file: usize,
}

fn declarations_by_name(
    declarations: Vec<AttachmentDeclaration>,
) -> Result<BTreeMap<String, DeclaredAttachment>, StoreError> {
    let mut declared = BTreeMap::new();
    for (file, declaration) in declarations.into_iter().enumerate() {
        if declared.contains_key(&declaration.name) {
            return Err(StoreError::DeclaredTwice(declaration.name));
        }
        let kind = declaration.kind;
        declared.insert(declaration.name, DeclaredAttachment { kind, file });
    }
    Ok(declared)
}

pub enum Created {
    Published(SessionSummary),
    Staged(SessionId),
}

#[derive(Debug, thiserror::Error)]
pub enum AttachmentError {
    #[error("attachment {0:?} was not declared when the session was created")]
    Undeclared(String),
    #[error("attachment {0:?} is already attached")]
    AlreadyAttached(String),
    #[error("attachment {0:?} is being attached")]
    BeingAttached(String),
    #[error("attachment {name:?} is not a usable {kind}: {source}")]
    Unusable {
        name: String,
        kind: AttachmentKind,
        #[source]
        source: UnusableAttachment,
    },
    #[error("declared attachments are not attached yet: {}", .0.join(", "))]
    NotAllAttached(Vec<String>),
    #[error("no attachment named {0:?}")]
    Unknown(String),
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("unknown session {0}")]
    UnknownSession(SessionId),
    #[error("session {0} is already decided")]
    AlreadyDecided(SessionId),
    #[error("session {0} cannot take this decision: {1}")]
    MisfittingAnchor(SessionId, MisfittingAnchor),
    #[error("session {0}: {1}")]
    Attachment(SessionId, AttachmentError),
    #[error("attachment {0:?} is declared twice")]
    DeclaredTwice(String),
    #[error(transparent)]
    Unfileable(UnfileableSession),
    #[error(transparent)]
    Storage(#[from] io::Error),
}

impl StoreError {
    pub fn into_response(self, context: &str) -> Response {
        let code = match &self {
            Self::UnknownSession(_) => ErrorCode::UnknownSession,
            Self::AlreadyDecided(_) => ErrorCode::AlreadyDecided,
            Self::Attachment(_, AttachmentError::Unusable { .. }) => ErrorCode::UnusableContent,
            Self::Attachment(
                _,
                AttachmentError::Undeclared(_)
                | AttachmentError::AlreadyAttached(_)
                | AttachmentError::BeingAttached(_)
                | AttachmentError::NotAllAttached(_)
                | AttachmentError::Unknown(_),
            )
            | Self::Unfileable(_)
            | Self::MisfittingAnchor(..)
            | Self::DeclaredTwice(_) => ErrorCode::MalformedRequest,
            Self::Storage(source) => {
                tracing::error!(context, error = %source, "storage failure");
                return Response::Error {
                    code: ErrorCode::Storage,
                    message: format!("{context}: {source}"),
                };
            }
        };
        match code {
            ErrorCode::MalformedRequest => Response::malformed(self),
            code => Response::Error {
                code,
                message: self.to_string(),
            },
        }
    }
}

impl Store {
    pub fn open(instance: Arc<Instance>) -> io::Result<Self> {
        let sessions_dir = SessionDir::sessions_dir(instance.home().root());
        create_owner_only_dir(&sessions_dir)?;
        let mut index = BTreeMap::new();
        for entry in fs::read_dir(&sessions_dir)? {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    tracing::warn!(
                        sessions = %sessions_dir.display(),
                        %error,
                        "skipping an unreadable entry in the sessions directory"
                    );
                    continue;
                }
            };
            if let Some(stray) = StrayStaging::recognise(&entry) {
                stray.discard();
                continue;
            }
            let id = entry
                .file_name()
                .to_str()
                .and_then(|name| SessionId::try_from(name.to_owned()).ok());
            let Some(id) = id else {
                tracing::warn!(
                    entry = %entry.path().display(),
                    "skipping an entry in the sessions directory that is not a session"
                );
                continue;
            };
            let session_dir = SessionDir::at(entry.path());
            match IndexedSession::load(&session_dir, &id) {
                Ok(indexed) => {
                    discard_stray_staging_in(session_dir.path());
                    index.insert(id, indexed);
                }
                Err(error) => tracing::warn!(
                    session = %entry.path().display(),
                    %error,
                    "skipping a corrupt session"
                ),
            }
        }
        Ok(Self {
            instance,
            index,
            staged: BTreeMap::new(),
        })
    }

    pub fn create(
        &mut self,
        new_session: NewSession,
        created_at: Timestamp,
    ) -> Result<Created, StoreError> {
        new_session.validate().map_err(StoreError::Unfileable)?;
        let NewSession {
            filing,
            snapshot,
            description,
            attachments,
        } = new_session;
        let declared = declarations_by_name(attachments)?;
        let recorded = RecordedSession {
            metadata: SessionMetadata {
                id: self.unused_id()?,
                created_at,
                filing,
            },
            read_at: None,
        };
        let directory = self.begin_session_directory(
            &recorded,
            &snapshot,
            description.as_ref(),
            !declared.is_empty(),
        )?;
        let diff_stat = DiffStat::of_snapshot(&recorded.metadata.filing.subject, &snapshot);
        let id = recorded.metadata.id.clone();
        if declared.is_empty() {
            directory.commit()?;
            let indexed = IndexedSession {
                recorded,
                diff_stat,
                decision: None,
                attachments: BTreeMap::new(),
            };
            let summary = indexed.summary();
            self.index.insert(id, indexed);
            return Ok(Created::Published(summary));
        }
        self.staged.insert(
            id.clone(),
            StagedSession {
                directory,
                metadata: recorded.metadata,
                diff_stat,
                declared,
                attached: BTreeMap::new(),
                attaching: BTreeSet::new(),
                discard_when_attaching_ends: false,
            },
        );
        Ok(Created::Staged(id))
    }

    fn begin_session_directory(
        &self,
        recorded: &RecordedSession,
        snapshot: &str,
        description: Option<&Description>,
        holds_attachments: bool,
    ) -> io::Result<StagedDirectory> {
        let metadata = &recorded.metadata;
        let record_json = SessionRecord::from(recorded)
            .to_json()
            .map_err(io::Error::other)?;
        let mut directory = StagedDirectory::begin(self.session_dir(&metadata.id).path())?;
        let staged = SessionDir::at(directory.path());
        let written = [
            (
                staged.snapshot(&metadata.filing.subject),
                snapshot.as_bytes(),
            ),
            (staged.record(), record_json.as_slice()),
        ]
        .into_iter()
        .chain(
            description.map(|description| (staged.description(), description.as_str().as_bytes())),
        )
        .try_for_each(|(path, contents)| write_staged_file(&path, contents))
        .and_then(|()| {
            if holds_attachments {
                directory.create_subdirectory(&staged.attachments())
            } else {
                Ok(())
            }
        });
        match written {
            Ok(()) => Ok(directory),
            Err(error) => {
                directory.discard();
                Err(error)
            }
        }
    }

    pub fn prepare_attachment<'a>(
        &mut self,
        id: &SessionId,
        name: String,
        data: &'a AttachmentData,
    ) -> Result<PreparedAttachment<'a>, StoreError> {
        let staged = self.live_staged_mut(id)?;
        let refuse = |error| StoreError::Attachment(id.clone(), error);
        let Some(&DeclaredAttachment { kind, file }) = staged.declared.get(&name) else {
            return Err(refuse(AttachmentError::Undeclared(name)));
        };
        if staged.attached.contains_key(&name) {
            return Err(refuse(AttachmentError::AlreadyAttached(name)));
        }
        if staged.attaching.contains(&name) {
            return Err(refuse(AttachmentError::BeingAttached(name)));
        }
        let details = AttachmentDetails::inspect(kind, data.as_bytes()).map_err(|source| {
            refuse(AttachmentError::Unusable {
                kind,
                name: name.clone(),
                source,
            })
        })?;
        staged.attaching.insert(name.clone());
        Ok(PreparedAttachment {
            id: id.clone(),
            name,
            path: SessionDir::at(staged.directory.path()).attachment(file),
            stored: StoredAttachment { details, file },
            data,
        })
    }

    pub fn finish_attachment(&mut self, write: AttachmentWrite) -> Result<(), StoreError> {
        let AttachmentWrite { id, name, written } = write;
        let Some(staged) = self.staged.get_mut(&id) else {
            return Err(StoreError::UnknownSession(id));
        };
        staged.attaching.remove(&name);
        if staged.discard_when_attaching_ends {
            self.discard_staged(&id);
            return Err(StoreError::UnknownSession(id));
        }
        staged.attached.insert(name, written?);
        Ok(())
    }

    pub fn commit(&mut self, id: &SessionId) -> Result<SessionSummary, StoreError> {
        let staged = self.live_staged(id)?;
        if let Some(name) = staged.attaching.first() {
            return Err(StoreError::Attachment(
                id.clone(),
                AttachmentError::BeingAttached(name.clone()),
            ));
        }
        let not_attached: Vec<String> = staged
            .declared
            .keys()
            .filter(|name| !staged.attached.contains_key(*name))
            .cloned()
            .collect();
        if !not_attached.is_empty() {
            return Err(StoreError::Attachment(
                id.clone(),
                AttachmentError::NotAllAttached(not_attached),
            ));
        }
        let staged = self
            .staged
            .remove(id)
            .expect("a staged session found a moment ago is still staged");
        let manifest = SessionDir::at(staged.directory.path()).attachment_manifest();
        let written = AttachmentManifest::from_iter(&staged.attached)
            .to_json()
            .map_err(io::Error::other)
            .and_then(|json| write_staged_file(&manifest, &json));
        if let Err(error) = written {
            staged.directory.discard();
            return Err(error.into());
        }
        staged.directory.commit()?;
        let indexed = IndexedSession {
            recorded: RecordedSession {
                metadata: staged.metadata,
                read_at: None,
            },
            diff_stat: staged.diff_stat,
            decision: None,
            attachments: staged.attached,
        };
        let summary = indexed.summary();
        self.index.insert(id.clone(), indexed);
        Ok(summary)
    }

    pub fn discard_staged(&mut self, id: &SessionId) {
        let Entry::Occupied(mut staged) = self.staged.entry(id.clone()) else {
            return;
        };
        if staged.get().attaching.is_empty() {
            staged.remove().directory.discard();
        } else {
            staged.get_mut().discard_when_attaching_ends = true;
        }
    }

    pub fn committed_attachment(
        &self,
        id: &SessionId,
        name: &str,
    ) -> Result<CommittedAttachment, StoreError> {
        let indexed = self.indexed(id)?;
        let Some(stored) = indexed.attachments.get(name) else {
            return Err(StoreError::Attachment(
                id.clone(),
                AttachmentError::Unknown(name.to_owned()),
            ));
        };
        let session_dir = self.session_dir(id);
        Ok(CommittedAttachment {
            id: id.clone(),
            kind: stored.details.kind(),
            path: session_dir.attachment(stored.file),
            session_dir,
        })
    }

    pub fn get(&self, id: &SessionId) -> Result<Session, StoreError> {
        let indexed = self.indexed(id)?;
        let session_dir = self.session_dir(id);
        let snapshot =
            fs::read_to_string(session_dir.snapshot(&indexed.recorded.metadata.filing.subject))?;
        let description = session_dir.read_description(id);
        Ok(Session {
            summary: indexed.summary(),
            snapshot,
            description,
            attachments: indexed
                .attachments
                .iter()
                .map(|(name, stored)| Attachment {
                    name: name.clone(),
                    details: stored.details,
                })
                .collect(),
        })
    }

    pub fn decide(
        &mut self,
        id: &SessionId,
        ruling: Ruling,
        decided_at: Timestamp,
    ) -> Result<(Decision, SessionSummary), StoreError> {
        let session_dir = self.session_dir(id);
        let indexed = self.indexed_mut(id)?;
        if indexed.decision.is_some() {
            return Err(StoreError::AlreadyDecided(id.clone()));
        }
        let subject = &indexed.recorded.metadata.filing.subject;
        let attachments = &indexed.attachments;
        ruling
            .annotations
            .iter()
            .try_for_each(|annotation| {
                annotation.anchor.fit(subject, |name| {
                    attachments.get(name).map(|stored| stored.details)
                })
            })
            .map_err(|misfit| StoreError::MisfittingAnchor(id.clone(), misfit))?;
        let decision = Decision { ruling, decided_at };
        let record_json = DecisionRecord::from(&decision)
            .to_json()
            .map_err(io::Error::other)?;
        write_new_file_atomically(&session_dir.decision(), &record_json)?;
        indexed.decision = Some(decision.clone());
        Ok((decision, indexed.summary()))
    }

    pub fn mark(
        &mut self,
        id: &SessionId,
        read: bool,
        now: Timestamp,
    ) -> Result<Option<SessionSummary>, StoreError> {
        let record_path = self.session_dir(id).record();
        let indexed = self.indexed_mut(id)?;
        if indexed.decision.is_some() {
            return Err(StoreError::AlreadyDecided(id.clone()));
        }
        if indexed.recorded.read_at.is_some() == read {
            return Ok(None);
        }
        let marked = RecordedSession {
            read_at: read.then_some(now),
            ..indexed.recorded.clone()
        };
        let record_json = SessionRecord::from(&marked)
            .to_json()
            .map_err(io::Error::other)?;
        replace_file_atomically(&record_path, &record_json)?;
        indexed.recorded = marked;
        Ok(Some(indexed.summary()))
    }

    pub fn decision(&self, id: &SessionId) -> Result<Option<&Decision>, StoreError> {
        Ok(self.indexed(id)?.decision.as_ref())
    }

    pub fn prune_decided_before(&mut self, cutoff: Timestamp) -> Vec<SessionId> {
        let expired: Vec<SessionId> = self
            .index
            .iter()
            .filter(|(_, indexed)| indexed.was_decided_before(cutoff))
            .map(|(id, _)| id.clone())
            .collect();
        let mut pruned = Vec::new();
        for id in expired {
            match remove_directory_atomically(self.session_dir(&id).path()) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    tracing::warn!(session = %id, "pruning a decided session whose directory is already gone");
                }
                Err(error) => {
                    tracing::warn!(session = %id, %error, "failed to prune a decided session");
                    continue;
                }
            }
            self.index.remove(&id);
            pruned.push(id);
        }
        pruned
    }

    fn live_staged(&self, id: &SessionId) -> Result<&StagedSession, StoreError> {
        self.staged
            .get(id)
            .filter(|staged| !staged.discard_when_attaching_ends)
            .ok_or_else(|| StoreError::UnknownSession(id.clone()))
    }

    fn live_staged_mut(&mut self, id: &SessionId) -> Result<&mut StagedSession, StoreError> {
        self.staged
            .get_mut(id)
            .filter(|staged| !staged.discard_when_attaching_ends)
            .ok_or_else(|| StoreError::UnknownSession(id.clone()))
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
        let mut summaries: Vec<_> = self.index.values().map(IndexedSession::summary).collect();
        summaries.sort_by(|a, b| {
            b.metadata
                .created_at
                .cmp(&a.metadata.created_at)
                .then_with(|| a.metadata.id.cmp(&b.metadata.id))
        });
        summaries
    }

    fn session_dir(&self, id: &SessionId) -> SessionDir {
        SessionDir::of(self.instance.home().root(), id)
    }

    fn unused_id(&self) -> io::Result<SessionId> {
        loop {
            let mut bytes = [0; SessionId::RANDOM_BYTES];
            getrandom::fill(&mut bytes).map_err(io::Error::other)?;
            let id = SessionId::from_random_bytes(bytes);
            let in_use = self.index.contains_key(&id) || self.staged.contains_key(&id);
            if !in_use && !self.session_dir(&id).path().exists() {
                return Ok(id);
            }
        }
    }
}

impl IndexedSession {
    fn load(session_dir: &SessionDir, id: &SessionId) -> Result<Self, CorruptSession> {
        let recorded = session_dir.read_recorded_session(id)?;
        let subject = &recorded.metadata.filing.subject;
        session_dir.ensure_snapshot_present(subject)?;
        Ok(Self {
            diff_stat: session_dir.read_diff_stat(subject),
            recorded,
            decision: session_dir.read_decision()?,
            attachments: session_dir.read_attachments()?,
        })
    }

    fn was_decided_before(&self, cutoff: Timestamp) -> bool {
        self.decision
            .as_ref()
            .is_some_and(|decision| decision.decided_at < cutoff)
    }

    fn summary(&self) -> SessionSummary {
        SessionSummary {
            metadata: self.recorded.metadata.clone(),
            diff_stat: self.diff_stat,
            read_at: self.recorded.read_at,
            decision: self.decision.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use obelus_protocol::test_support::{
        MARKDOWN_SNAPSHOT, PATCH_SNAPSHOT, annotate_decision, annotate_session, review_decision,
        review_session, session_id,
    };

    use jiff::SignedDuration;
    use obelus_protocol::{Home, Verdict};

    use super::*;
    use crate::instance::ClaimError;

    impl Store {
        fn create_published(
            &mut self,
            new_session: NewSession,
            created_at: Timestamp,
        ) -> Result<SessionSummary, StoreError> {
            match self.create(new_session, created_at)? {
                Created::Published(summary) => Ok(summary),
                Created::Staged(id) => panic!("{id} was staged rather than published"),
            }
        }
    }

    fn session_dir(root: &Path, id: &SessionId) -> PathBuf {
        SessionDir::of(root, id).path().to_path_buf()
    }

    fn open_store(root: &Path) -> Store {
        Store::open(Arc::new(Instance::claim(&Home::new(root)).unwrap())).unwrap()
    }

    fn at(timestamp: &str) -> Timestamp {
        timestamp.parse().unwrap()
    }

    #[test]
    fn the_instance_lock_is_held_until_the_store_is_dropped() {
        let root = tempfile::tempdir().unwrap();
        let store = open_store(root.path());

        assert!(matches!(
            Instance::claim(&Home::new(root.path())),
            Err(ClaimError::HeldElsewhere)
        ));
        drop(store);
        assert!(Instance::claim(&Home::new(root.path())).is_ok());
    }

    #[test]
    fn create_writes_metadata_and_content_into_the_session_directory() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());

        let metadata = store
            .create_published(
                annotate_session("Spec", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap()
            .metadata;

        let dir = root.path().join("sessions").join(metadata.id.as_str());
        let record =
            SessionRecord::from_json(&fs::read(dir.join("session.json")).unwrap()).unwrap();
        let on_disk = RecordedSession::try_from(record).unwrap();
        assert_eq!(on_disk.metadata, metadata);
        assert_eq!(on_disk.read_at, None);
        assert_eq!(
            fs::read_to_string(dir.join("content.md")).unwrap(),
            MARKDOWN_SNAPSHOT
        );
    }

    #[test]
    fn create_writes_a_review_snapshot_as_a_patch() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());

        let metadata = store
            .create_published(review_session("Diff", "/repo"), at("2026-11-29T10:00:00Z"))
            .unwrap()
            .metadata;

        let dir = root.path().join("sessions").join(metadata.id.as_str());
        assert_eq!(
            fs::read_to_string(dir.join("snapshot.patch")).unwrap(),
            PATCH_SNAPSHOT
        );
        assert!(!dir.join("content.md").exists());
        assert_eq!(store.get(&metadata.id).unwrap().snapshot, PATCH_SNAPSHOT);
    }

    #[test]
    fn a_review_description_is_stored_beside_its_snapshot_and_got_with_it_after_a_reopen() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let id = store
            .create_published(
                NewSession {
                    description: Some("Start with `a.txt`.\n".parse().unwrap()),
                    ..review_session("Diff", "/repo")
                },
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap()
            .metadata
            .id;

        assert_eq!(
            fs::read_to_string(session_dir(root.path(), &id).join("description.md")).unwrap(),
            "Start with `a.txt`.\n"
        );
        drop(store);
        let reopened = open_store(root.path());
        assert_eq!(
            reopened.get(&id).unwrap().description,
            Some("Start with `a.txt`.\n".parse().unwrap())
        );
    }

    #[test]
    fn a_session_filed_without_a_description_has_no_description_file_and_none_when_got() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let id = store
            .create_published(review_session("Diff", "/repo"), at("2026-11-29T10:00:00Z"))
            .unwrap()
            .metadata
            .id;

        assert!(
            !session_dir(root.path(), &id)
                .join("description.md")
                .exists()
        );
        drop(store);
        let reopened = open_store(root.path());
        assert_eq!(reopened.get(&id).unwrap().description, None);
    }

    #[test]
    fn a_review_whose_description_cannot_be_read_is_got_without_one() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let id = store
            .create_published(
                NewSession {
                    description: Some("Start with `a.txt`.\n".parse().unwrap()),
                    ..review_session("Diff", "/repo")
                },
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap()
            .metadata
            .id;
        fs::write(
            session_dir(root.path(), &id).join("description.md"),
            b"\xff\xfe",
        )
        .unwrap();

        let session = store.get(&id).unwrap();

        assert_eq!(session.snapshot, PATCH_SNAPSHOT);
        assert_eq!(session.description, None);
    }

    #[test]
    fn get_returns_the_snapshot_that_was_filed() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let metadata = store
            .create_published(
                annotate_session("Spec", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap()
            .metadata;

        let session = store.get(&metadata.id).unwrap();

        assert_eq!(session.summary.metadata, metadata);
        assert_eq!(session.snapshot, MARKDOWN_SNAPSHOT);
    }

    #[test]
    fn get_of_an_unknown_id_is_an_unknown_session() {
        let root = tempfile::tempdir().unwrap();
        let store = open_store(root.path());
        let unknown = session_id("ob-zzzzzz");

        assert!(matches!(
            store.get(&unknown),
            Err(StoreError::UnknownSession(id)) if id == unknown
        ));
    }

    fn filed(store: &mut Store) -> SessionId {
        store
            .create_published(
                annotate_session("Spec", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap()
            .metadata
            .id
    }

    #[test]
    fn a_filed_session_is_pending_until_decided() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let id = filed(&mut store);

        assert_eq!(store.decision(&id).unwrap(), None);
    }

    #[test]
    fn decide_writes_the_decision_beside_the_session_and_answers_with_it() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let id = filed(&mut store);
        let expected = annotate_decision("2026-11-29T12:00:00Z");

        let (decision, _) = store
            .decide(&id, expected.ruling.clone(), expected.decided_at)
            .unwrap();

        assert_eq!(decision, expected);
        assert_eq!(store.decision(&id).unwrap(), Some(&expected));
        assert_eq!(
            SessionDir::of(root.path(), &id)
                .read_decision()
                .unwrap()
                .unwrap(),
            expected
        );
    }

    #[test]
    fn a_decided_session_is_summarised_listed_and_got_with_its_decision() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let id = filed(&mut store);
        let decision = annotate_decision("2026-11-29T12:00:00Z");
        assert_eq!(store.get(&id).unwrap().summary.decision, None);

        let (_, summary) = store
            .decide(&id, decision.ruling.clone(), decision.decided_at)
            .unwrap();

        assert_eq!(summary.metadata.id, id);
        assert_eq!(summary.decision, Some(decision));
        assert_eq!(store.list(), std::slice::from_ref(&summary));
        assert_eq!(store.get(&id).unwrap().summary, summary);
    }

    #[test]
    fn a_second_decision_is_refused_and_the_first_stands() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let id = filed(&mut store);
        let first = annotate_decision("2026-11-29T12:00:00Z");
        store
            .decide(&id, first.ruling.clone(), first.decided_at)
            .unwrap();
        let second = Ruling {
            verdict: Verdict::Dismissed,
            comment: None,
            annotations: Vec::new(),
        };

        let refused = store.decide(&id, second, at("2026-11-29T13:00:00Z"));

        assert!(
            matches!(&refused, Err(StoreError::AlreadyDecided(refused_id)) if *refused_id == id),
            "{refused:?}"
        );
        assert_eq!(store.decision(&id).unwrap(), Some(&first));
        assert_eq!(
            SessionDir::of(root.path(), &id)
                .read_decision()
                .unwrap()
                .unwrap(),
            first
        );
    }

    #[test]
    fn a_ruling_anchored_for_the_other_kind_of_session_is_refused_and_nothing_is_stored() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let annotate = filed(&mut store);
        let review = store
            .create_published(review_session("Diff", "/repo"), at("2026-11-29T10:00:00Z"))
            .unwrap()
            .metadata
            .id;
        let mut partly_misfitting = annotate_decision("2026-11-29T12:00:00Z").ruling;
        partly_misfitting
            .annotations
            .extend(review_decision("2026-11-29T12:00:00Z").ruling.annotations);
        let decided_at = at("2026-11-29T12:00:00Z");

        let refusals = [
            (&review, annotate_decision("2026-11-29T12:00:00Z").ruling),
            (&annotate, review_decision("2026-11-29T12:00:00Z").ruling),
            (&annotate, partly_misfitting),
        ]
        .map(|(id, ruling)| store.decide(id, ruling, decided_at));

        let misfits = refusals.map(|refused| match refused {
            Err(StoreError::MisfittingAnchor(id, misfit)) => (id, misfit),
            other => panic!("expected a misfitting anchor, got {other:?}"),
        });
        assert_eq!(
            misfits,
            [
                (review.clone(), MisfittingAnchor::ReviewNeedsDiffLines),
                (annotate.clone(), MisfittingAnchor::AnnotateNeedsFileLines),
                (annotate.clone(), MisfittingAnchor::AnnotateNeedsFileLines),
            ]
        );
        for id in [&annotate, &review] {
            assert_eq!(store.decision(id).unwrap(), None);
            assert!(!session_dir(root.path(), id).join("decision.json").exists());
        }
    }

    #[test]
    fn deciding_or_asking_after_an_unknown_session_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let unknown = session_id("ob-zzzzzz");
        let decision = annotate_decision("2026-11-29T12:00:00Z");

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
        let mut store = open_store(root.path());
        let older = store
            .create_published(
                annotate_session("Older", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap()
            .metadata;
        let newer = store
            .create_published(
                annotate_session("Newer", "/repo"),
                at("2026-11-29T11:00:00Z"),
            )
            .unwrap()
            .metadata;

        assert_ne!(older.id, newer.id);
        let pending = |metadata: SessionMetadata| SessionSummary {
            metadata,
            diff_stat: None,
            read_at: None,
            decision: None,
        };
        assert_eq!(store.list(), [pending(newer), pending(older)]);
    }

    #[test]
    fn reopening_reloads_pending_and_decided_sessions_from_disk() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let pending = filed(&mut store);
        let decided = filed(&mut store);
        let decision = annotate_decision("2026-11-29T12:00:00Z");
        store
            .decide(&decided, decision.ruling.clone(), decision.decided_at)
            .unwrap();
        let listed = store.list();
        drop(store);

        let reopened = open_store(root.path());

        assert_eq!(reopened.list(), listed);
        assert_eq!(reopened.decision(&pending).unwrap(), None);
        assert_eq!(reopened.decision(&decided).unwrap(), Some(&decision));
        assert_eq!(reopened.get(&pending).unwrap().snapshot, MARKDOWN_SNAPSHOT);
    }

    #[test]
    fn a_review_is_summarised_with_the_diff_stat_of_its_patch_and_keeps_it_across_a_reopen() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let review = store
            .create_published(review_session("Diff", "/repo"), at("2026-11-29T10:00:00Z"))
            .unwrap();
        let annotate = store
            .create_published(annotate_session("Doc", "/repo"), at("2026-11-29T11:00:00Z"))
            .unwrap();
        drop(store);

        let reopened = open_store(root.path());

        assert_eq!(
            review.diff_stat,
            Some(DiffStat {
                files: 1,
                additions: 1,
                deletions: 1,
            })
        );
        assert_eq!(annotate.diff_stat, None);
        assert_eq!(reopened.list(), [annotate, review]);
    }

    #[test]
    fn a_review_whose_patch_cannot_be_read_is_still_listed_without_a_diff_stat() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let review = store
            .create_published(review_session("Diff", "/repo"), at("2026-11-29T10:00:00Z"))
            .unwrap();
        drop(store);
        fs::write(
            session_dir(root.path(), &review.metadata.id).join("snapshot.patch"),
            [0xff, 0xfe, b'\n'],
        )
        .unwrap();

        let reopened = open_store(root.path());

        assert_eq!(
            reopened.list(),
            [SessionSummary {
                diff_stat: None,
                ..review
            }]
        );
    }

    #[test]
    fn reopening_skips_entries_it_cannot_read_and_leaves_them_on_disk() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let readable = filed(&mut store);
        let moved = filed(&mut store);
        drop(store);
        let misplaced = session_dir(root.path(), &session_id("ob-zzzzzz"));
        fs::rename(session_dir(root.path(), &moved), &misplaced).unwrap();

        let reopened = open_store(root.path());

        assert_eq!(
            reopened
                .list()
                .into_iter()
                .map(|summary| summary.metadata.id)
                .collect::<Vec<_>>(),
            [readable]
        );
        assert!(misplaced.exists());
    }

    #[test]
    fn reopening_removes_stray_staging_beside_sessions_and_inside_loaded_ones() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let interrupted = filed(&mut store);
        drop(store);
        let stray_session = SessionDir::sessions_dir(root.path()).join(".staging-ob-yyyyyy");
        fs::create_dir(&stray_session).unwrap();
        fs::write(stray_session.join("session.json"), b"{").unwrap();
        let stray_decision = session_dir(root.path(), &interrupted).join(".staging-decision.json");
        fs::write(&stray_decision, b"{").unwrap();

        let reopened = open_store(root.path());

        assert!(!stray_session.exists());
        assert!(!stray_decision.exists());
        assert_eq!(reopened.decision(&interrupted).unwrap(), None);
    }

    #[test]
    fn reopening_leaves_a_corrupt_session_exactly_as_it_was() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let corrupt = filed(&mut store);
        drop(store);
        let dir = session_dir(root.path(), &corrupt);
        fs::write(dir.join("session.json"), b"not json").unwrap();
        fs::write(dir.join(".staging-decision.json"), b"{").unwrap();

        let reopened = open_store(root.path());

        assert!(reopened.list().is_empty());
        assert!(dir.join(".staging-decision.json").exists());
        assert_eq!(fs::read(dir.join("session.json")).unwrap(), b"not json");
    }

    #[test]
    fn reopening_skips_a_session_whose_snapshot_is_missing_or_not_a_file_and_leaves_it_on_disk() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let intact = filed(&mut store);
        let annotate = filed(&mut store);
        let shadowed = filed(&mut store);
        let review = store
            .create_published(review_session("Diff", "/repo"), at("2026-11-29T10:00:00Z"))
            .unwrap()
            .metadata
            .id;
        drop(store);
        fs::remove_file(session_dir(root.path(), &annotate).join("content.md")).unwrap();
        fs::remove_file(session_dir(root.path(), &review).join("snapshot.patch")).unwrap();
        let shadowed_snapshot = session_dir(root.path(), &shadowed).join("content.md");
        fs::remove_file(&shadowed_snapshot).unwrap();
        fs::create_dir(&shadowed_snapshot).unwrap();

        let reopened = open_store(root.path());

        assert_eq!(
            reopened
                .list()
                .into_iter()
                .map(|summary| summary.metadata.id)
                .collect::<Vec<_>>(),
            [intact]
        );
        assert!(
            session_dir(root.path(), &annotate)
                .join("session.json")
                .exists()
        );
        assert!(
            session_dir(root.path(), &review)
                .join("session.json")
                .exists()
        );
        assert!(shadowed_snapshot.is_dir());
    }

    #[test]
    fn reopening_skips_a_session_whose_decision_is_corrupt_rather_than_reopening_it() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let decided = filed(&mut store);
        drop(store);
        fs::write(
            session_dir(root.path(), &decided).join("decision.json"),
            b"not json",
        )
        .unwrap();

        let reopened = open_store(root.path());

        assert!(matches!(
            reopened.decision(&decided),
            Err(StoreError::UnknownSession(_))
        ));
    }

    #[test]
    fn pruning_deletes_only_sessions_decided_before_the_cutoff() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let pending = filed(&mut store);
        let expired = filed(&mut store);
        let at_cutoff = filed(&mut store);
        let cutoff = at("2026-12-01T00:00:00Z");
        let ruling = annotate_decision("2026-11-29T12:00:00Z").ruling;
        store
            .decide(
                &expired,
                ruling.clone(),
                cutoff - SignedDuration::from_secs(1),
            )
            .unwrap();
        store.decide(&at_cutoff, ruling, cutoff).unwrap();

        let pruned = store.prune_decided_before(cutoff);

        assert_eq!(pruned, std::slice::from_ref(&expired));
        assert!(!session_dir(root.path(), &expired).exists());
        assert!(matches!(
            store.get(&expired),
            Err(StoreError::UnknownSession(_))
        ));
        let mut kept: Vec<_> = store
            .list()
            .into_iter()
            .map(|summary| summary.metadata.id)
            .collect();
        kept.sort();
        let mut expected = vec![pending, at_cutoff];
        expected.sort();
        assert_eq!(kept, expected);
        assert_eq!(
            SessionDir::sessions_dir(root.path())
                .read_dir()
                .unwrap()
                .count(),
            2
        );
    }

    #[test]
    fn pruning_never_deletes_a_pending_session_however_old() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let pending = filed(&mut store);

        let pruned = store.prune_decided_before(Timestamp::MAX);

        assert!(pruned.is_empty());
        assert_eq!(store.decision(&pending).unwrap(), None);
    }

    fn decided_session(store: &mut Store) -> SessionId {
        let id = filed(store);
        let decision = annotate_decision("2026-11-29T12:00:00Z");
        store
            .decide(&id, decision.ruling, decision.decided_at)
            .unwrap();
        id
    }

    #[test]
    fn a_session_whose_directory_cannot_be_removed_stays_listed_until_a_later_prune() {
        use std::os::unix::fs::PermissionsExt;

        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let decided = decided_session(&mut store);
        let sessions = SessionDir::sessions_dir(root.path());
        let writable = fs::metadata(&sessions).unwrap().permissions();
        fs::set_permissions(&sessions, fs::Permissions::from_mode(0o500)).unwrap();

        let refused = store.prune_decided_before(Timestamp::MAX);
        fs::set_permissions(&sessions, writable).unwrap();
        let retried = store.prune_decided_before(Timestamp::MAX);

        assert!(refused.is_empty());
        assert_eq!(retried, std::slice::from_ref(&decided));
        assert!(!session_dir(root.path(), &decided).exists());
    }

    #[test]
    fn a_decided_session_whose_directory_is_already_gone_is_pruned() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let decided = decided_session(&mut store);
        fs::remove_dir_all(session_dir(root.path(), &decided)).unwrap();

        let pruned = store.prune_decided_before(Timestamp::MAX);

        assert_eq!(pruned, std::slice::from_ref(&decided));
        assert!(store.list().is_empty());
    }

    #[test]
    fn marking_a_session_read_records_when_and_survives_a_reopen() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let id = store
            .create_published(
                annotate_session("Spec", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap()
            .metadata
            .id;

        let marked = store.mark(&id, true, at("2026-11-29T11:00:00Z")).unwrap();
        drop(store);
        let reopened = open_store(root.path());

        let read_at = Some(at("2026-11-29T11:00:00Z"));
        assert_eq!(marked.map(|summary| summary.read_at), Some(read_at));
        assert_eq!(reopened.list()[0].read_at, read_at);
    }

    #[test]
    fn marking_a_read_session_unread_clears_it_on_disk() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let id = store
            .create_published(
                annotate_session("Spec", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap()
            .metadata
            .id;
        store.mark(&id, true, at("2026-11-29T11:00:00Z")).unwrap();

        let marked = store.mark(&id, false, at("2026-11-29T12:00:00Z")).unwrap();
        drop(store);
        let reopened = open_store(root.path());

        assert_eq!(marked.map(|summary| summary.read_at), Some(None));
        assert_eq!(reopened.list()[0].read_at, None);
    }

    #[test]
    fn marking_a_session_with_the_state_it_has_changes_nothing() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let id = store
            .create_published(
                annotate_session("Spec", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap()
            .metadata
            .id;

        let unread_again = store.mark(&id, false, at("2026-11-29T11:00:00Z")).unwrap();
        store.mark(&id, true, at("2026-11-29T12:00:00Z")).unwrap();
        let read_again = store.mark(&id, true, at("2026-11-29T13:00:00Z")).unwrap();

        assert_eq!(unread_again, None);
        assert_eq!(read_again, None);
        assert_eq!(store.list()[0].read_at, Some(at("2026-11-29T12:00:00Z")));
    }

    #[test]
    fn a_decided_or_unknown_session_cannot_be_marked() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let id = store
            .create_published(
                annotate_session("Spec", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap()
            .metadata
            .id;
        store
            .decide(
                &id,
                annotate_decision("2026-11-29T11:00:00Z").ruling,
                at("2026-11-29T11:00:00Z"),
            )
            .unwrap();
        let unknown = session_id("ob-zzzzzz");

        let decided = store.mark(&id, true, at("2026-11-29T12:00:00Z"));
        let missing = store.mark(&unknown, true, at("2026-11-29T12:00:00Z"));

        assert!(
            matches!(&decided, Err(StoreError::AlreadyDecided(refused)) if *refused == id),
            "{decided:?}"
        );
        assert!(
            matches!(&missing, Err(StoreError::UnknownSession(refused)) if *refused == unknown),
            "{missing:?}"
        );
        assert_eq!(store.list()[0].read_at, None);
    }

    #[test]
    fn a_staged_session_cannot_be_marked() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let mut session = annotate_session("Shots", "/repo");
        session.attachments = vec![AttachmentDeclaration {
            name: "queue.png".to_owned(),
            kind: AttachmentKind::Image,
        }];
        let Created::Staged(id) = store.create(session, at("2026-11-29T10:00:00Z")).unwrap() else {
            panic!("a session declaring attachments is staged");
        };

        let marked = store.mark(&id, true, at("2026-11-29T11:00:00Z"));

        assert!(
            matches!(&marked, Err(StoreError::UnknownSession(refused)) if *refused == id),
            "{marked:?}"
        );
    }

    #[test]
    fn a_failed_mark_leaves_the_session_as_it_was() {
        let root = tempfile::tempdir().unwrap();
        let mut store = open_store(root.path());
        let id = store
            .create_published(
                annotate_session("Spec", "/repo"),
                at("2026-11-29T10:00:00Z"),
            )
            .unwrap()
            .metadata
            .id;
        fs::remove_dir_all(session_dir(root.path(), &id)).unwrap();

        let marked = store.mark(&id, true, at("2026-11-29T11:00:00Z"));

        assert!(matches!(marked, Err(StoreError::Storage(_))), "{marked:?}");
        assert_eq!(store.list()[0].read_at, None);
    }

    #[test]
    fn a_storage_failure_is_coded_storage_and_keeps_its_context() {
        let response = StoreError::Storage(io::Error::other("disk full"))
            .into_response("failed to store session");

        assert_eq!(
            response,
            Response::Error {
                code: ErrorCode::Storage,
                message: "failed to store session: disk full".to_owned(),
            }
        );
    }
}
