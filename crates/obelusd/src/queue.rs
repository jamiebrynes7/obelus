use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use obelus_protocol::{
    AttachmentData, AttachmentKind, Decision, Event, NewSession, Ruling, Session, SessionId,
    SessionSummary,
};
use tokio::sync::broadcast;

use crate::clock::Clock;
use crate::store::{Created, Store, StoreError};

const EVENT_BACKLOG: usize = 256;

pub struct Queue {
    store: Mutex<Store>,
    events: broadcast::Sender<Event>,
    clock: Arc<dyn Clock>,
}

impl Queue {
    pub fn new(store: Store, clock: Arc<dyn Clock>) -> Self {
        Self {
            store: Mutex::new(store),
            events: broadcast::Sender::new(EVENT_BACKLOG),
            clock,
        }
    }

    pub fn create(&self, new_session: NewSession) -> Result<Created, StoreError> {
        let mut store = self.lock();
        let filed = store.create(new_session, self.clock.now())?;
        if let Created::Published(session) = &filed {
            self.announce_created(session.clone());
        }
        Ok(filed)
    }

    pub fn attach(
        &self,
        id: &SessionId,
        name: String,
        data: &AttachmentData,
    ) -> Result<(), StoreError> {
        let prepared = self.lock().prepare_attachment(id, name, data)?;
        let write = prepared.write();
        self.lock().finish_attachment(write)
    }

    pub fn commit(&self, id: &SessionId) -> Result<(), StoreError> {
        let mut store = self.lock();
        let session = store.commit(id)?;
        self.announce_created(session);
        Ok(())
    }

    pub fn discard_staged(&self, ids: impl IntoIterator<Item = SessionId>) {
        let mut store = self.lock();
        for id in ids {
            tracing::info!(session = %id, "discarding a session its connection never committed");
            store.discard_staged(&id);
        }
    }

    pub fn attachment(
        &self,
        id: &SessionId,
        name: &str,
    ) -> Result<(AttachmentKind, AttachmentData), StoreError> {
        let committed = self.lock().committed_attachment(id, name)?;
        committed.read()
    }

    fn announce_created(&self, session: SessionSummary) {
        let _undelivered_without_subscribers = self.events.send(Event::Created { session });
    }

    pub fn get(&self, id: &SessionId) -> Result<Session, StoreError> {
        self.lock().get(id)
    }

    pub fn decide(&self, id: &SessionId, ruling: Ruling) -> Result<Decision, StoreError> {
        let mut store = self.lock();
        let (decision, session) = store.decide(id, ruling, self.clock.now())?;
        let _undelivered_without_subscribers = self.events.send(Event::Decided { session });
        Ok(decision)
    }

    pub fn mark(&self, id: &SessionId, read: bool) -> Result<(), StoreError> {
        let mut store = self.lock();
        if let Some(session) = store.mark(id, read, self.clock.now())? {
            let _undelivered_without_subscribers = self.events.send(Event::Marked { session });
        }
        Ok(())
    }

    pub fn decision(&self, id: &SessionId) -> Result<Option<Decision>, StoreError> {
        Ok(self.lock().decision(id)?.cloned())
    }

    pub fn prune_decided_longer_ago_than(&self, retention: Duration) {
        let mut store = self.lock();
        let now = self.clock.now();
        let Ok(cutoff) = now.checked_sub(retention) else {
            tracing::warn!(%now, ?retention, "skipping a prune: the retention reaches before the earliest timestamp");
            return;
        };
        for id in store.prune_decided_before(cutoff) {
            tracing::info!(session = %id, "pruned a decided session");
            let _undelivered_without_subscribers = self.events.send(Event::Pruned { id });
        }
    }

    pub fn list(&self) -> Vec<SessionSummary> {
        self.lock().list()
    }

    pub fn subscribe(&self) -> (Vec<SessionSummary>, broadcast::Receiver<Event>) {
        let store = self.lock();
        (store.list(), self.events.subscribe())
    }

    pub fn events(&self) -> broadcast::Receiver<Event> {
        self.events.subscribe()
    }

    fn lock(&self) -> MutexGuard<'_, Store> {
        self.store.lock().expect("store lock poisoned")
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::mpsc;

    use jiff::{SignedDuration, Timestamp};
    use obelus_protocol::Home;
    use obelus_protocol::test_support::{
        annotate_decision, annotate_session, image_details, png_header,
    };
    use obelus_protocol::{AttachmentDeclaration, AttachmentDetails};
    use tokio::sync::broadcast::error::TryRecvError;

    use super::*;
    use crate::instance::Instance;
    use crate::store::session_dir::SessionDir;
    use crate::store::{AttachmentError, PreparedAttachment};
    use crate::test_support::TestClock;

    const RETENTION: Duration = Duration::from_secs(30 * 24 * 60 * 60);

    fn published_id(filed: Created) -> SessionId {
        match filed {
            Created::Published(session) => session.metadata.id,
            Created::Staged(id) => panic!("{id} was staged rather than published"),
        }
    }

    fn queue_on(root: &Path, clock: Arc<TestClock>) -> Queue {
        let store = Store::open(Arc::new(Instance::claim(&Home::new(root)).unwrap())).unwrap();
        Queue::new(store, clock)
    }

    #[test]
    fn pruning_tells_subscribers_which_decided_sessions_outlived_the_retention() {
        let root = tempfile::tempdir().unwrap();
        let clock = Arc::new(TestClock::new());
        let queue = queue_on(root.path(), Arc::clone(&clock));
        let decided_at: Timestamp = "2027-01-01T00:00:00Z".parse().unwrap();
        clock.set(decided_at);
        let pending = published_id(queue.create(annotate_session("Pending", "/repo")).unwrap());
        let expired = published_id(queue.create(annotate_session("Expired", "/repo")).unwrap());
        let recent = published_id(queue.create(annotate_session("Recent", "/repo")).unwrap());
        let ruling = annotate_decision("2027-01-01T00:00:00Z").ruling;
        queue.decide(&expired, ruling.clone()).unwrap();
        clock.set(decided_at + SignedDuration::from_hours(24));
        queue.decide(&recent, ruling).unwrap();
        let (_, mut events) = queue.subscribe();
        clock.set(
            decided_at
                + SignedDuration::try_from(RETENTION).unwrap()
                + SignedDuration::from_hours(1),
        );

        queue.prune_decided_longer_ago_than(RETENTION);

        assert_eq!(events.try_recv().unwrap(), Event::Pruned { id: expired });
        assert_eq!(events.try_recv().unwrap_err(), TryRecvError::Empty);
        let mut listed: Vec<_> = queue.list().into_iter().map(|s| s.metadata.id).collect();
        listed.sort();
        let mut kept = vec![pending, recent];
        kept.sort();
        assert_eq!(listed, kept);
    }

    fn staged_with_a_declared_image(queue: &Queue) -> SessionId {
        let mut session = annotate_session("Shots", "/repo");
        session.attachments = vec![AttachmentDeclaration {
            name: "queue.png".to_owned(),
            kind: AttachmentKind::Image,
        }];
        let Created::Staged(id) = queue.create(session).unwrap() else {
            panic!("a session declaring attachments is staged");
        };
        id
    }

    fn committed_with_an_image(queue: &Queue, image: &[u8]) -> SessionId {
        let id = staged_with_a_declared_image(queue);
        queue
            .attach(
                &id,
                "queue.png".to_owned(),
                &AttachmentData::new(image.to_vec()),
            )
            .unwrap();
        queue.commit(&id).unwrap();
        id
    }

    fn stored_image_of(queue: &Queue, id: &SessionId) -> PathBuf {
        queue
            .lock()
            .committed_attachment(id, "queue.png")
            .unwrap()
            .path()
            .to_owned()
    }

    fn fifo_at(path: &Path) {
        fs::remove_file(path).unwrap();
        let made = std::process::Command::new("mkfifo")
            .arg(path)
            .status()
            .unwrap();
        assert!(made.success(), "mkfifo failed: {made}");
    }

    fn opened_for_writing_once_read(fifo: &Path) -> fs::File {
        let (opened_tx, opened_rx) = mpsc::channel();
        let fifo = fifo.to_owned();
        std::thread::spawn(move || opened_tx.send(fs::OpenOptions::new().write(true).open(fifo)));
        opened_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("the attachment was never opened for reading")
            .unwrap()
    }

    #[test]
    fn the_queue_answers_while_an_attachment_is_being_read() {
        let root = tempfile::tempdir().unwrap();
        let queue = queue_on(root.path(), Arc::new(TestClock::new()));
        let image = png_header(4, 3);
        let id = committed_with_an_image(&queue, &image);
        let stored = stored_image_of(&queue, &id);
        fifo_at(&stored);

        let (listed_tx, listed_rx) = mpsc::channel();
        std::thread::scope(|scope| {
            let reading = scope.spawn(|| queue.attachment(&id, "queue.png"));
            let mut feed = opened_for_writing_once_read(&stored);
            scope.spawn(|| listed_tx.send(queue.list().len()).unwrap());
            let listed = listed_rx.recv_timeout(Duration::from_secs(5));
            feed.write_all(&image).unwrap();
            drop(feed);

            assert_eq!(listed, Ok(1), "list waited behind the attachment read");
            let (kind, data) = reading.join().unwrap().unwrap();
            assert_eq!(kind, AttachmentKind::Image);
            assert_eq!(data.as_bytes(), image.as_slice());
            assert_eq!(
                AttachmentDetails::inspect(kind, data.as_bytes()).unwrap(),
                image_details(4, 3)
            );
        });
    }

    #[test]
    fn an_attachment_whose_session_went_before_it_was_read_is_of_an_unknown_session() {
        let root = tempfile::tempdir().unwrap();
        let queue = queue_on(root.path(), Arc::new(TestClock::new()));
        let id = committed_with_an_image(&queue, &png_header(4, 3));
        let committed = queue.lock().committed_attachment(&id, "queue.png").unwrap();
        let session_dir = committed.path().parent().unwrap().parent().unwrap();
        fs::remove_dir_all(session_dir).unwrap();

        assert!(matches!(
            committed.read(),
            Err(StoreError::UnknownSession(gone)) if gone == id
        ));
    }

    fn prepared_image<'a>(
        queue: &Queue,
        id: &SessionId,
        data: &'a AttachmentData,
    ) -> Result<PreparedAttachment<'a>, StoreError> {
        queue
            .lock()
            .prepare_attachment(id, "queue.png".to_owned(), data)
    }

    fn sessions_dir_entries(root: &Path) -> Vec<String> {
        let mut entries: Vec<String> = fs::read_dir(SessionDir::sessions_dir(root))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        entries.sort();
        entries
    }

    #[test]
    fn a_second_attach_to_a_name_being_attached_is_refused_while_the_first_writes() {
        let root = tempfile::tempdir().unwrap();
        let queue = queue_on(root.path(), Arc::new(TestClock::new()));
        let id = staged_with_a_declared_image(&queue);
        let data = AttachmentData::new(png_header(4, 3));
        let first = prepared_image(&queue, &id, &data).unwrap();

        assert!(matches!(
            prepared_image(&queue, &id, &data),
            Err(StoreError::Attachment(_, AttachmentError::BeingAttached(name))) if name == "queue.png"
        ));
        queue.lock().finish_attachment(first.write()).unwrap();
        assert!(matches!(
            prepared_image(&queue, &id, &data),
            Err(StoreError::Attachment(_, AttachmentError::AlreadyAttached(name))) if name == "queue.png"
        ));
        queue.commit(&id).unwrap();
    }

    #[test]
    fn a_session_discarded_while_an_attach_writes_into_it_goes_once_the_write_finishes() {
        let root = tempfile::tempdir().unwrap();
        let queue = queue_on(root.path(), Arc::new(TestClock::new()));
        let id = staged_with_a_declared_image(&queue);
        let data = AttachmentData::new(png_header(4, 3));
        let prepared = prepared_image(&queue, &id, &data).unwrap();

        queue.discard_staged([id.clone()]);
        assert_eq!(sessions_dir_entries(root.path()).len(), 1);
        assert!(matches!(
            queue.commit(&id),
            Err(StoreError::UnknownSession(gone)) if gone == id
        ));
        assert!(matches!(
            prepared_image(&queue, &id, &data),
            Err(StoreError::UnknownSession(gone)) if gone == id
        ));
        let write = prepared.write();

        assert!(matches!(
            queue.lock().finish_attachment(write),
            Err(StoreError::UnknownSession(gone)) if gone == id
        ));
        assert_eq!(sessions_dir_entries(root.path()), Vec::<String>::new());
        assert!(matches!(
            prepared_image(&queue, &id, &data),
            Err(StoreError::UnknownSession(gone)) if gone == id
        ));
    }

    #[test]
    fn a_session_waits_to_be_discarded_until_its_last_attach_finishes() {
        let root = tempfile::tempdir().unwrap();
        let queue = queue_on(root.path(), Arc::new(TestClock::new()));
        let mut session = annotate_session("Shots", "/repo");
        session.attachments = ["a.png", "b.png"]
            .map(|name| AttachmentDeclaration {
                name: name.to_owned(),
                kind: AttachmentKind::Image,
            })
            .to_vec();
        let Created::Staged(id) = queue.create(session).unwrap() else {
            panic!("a session declaring attachments is staged");
        };
        let data = AttachmentData::new(png_header(4, 3));
        let [a, b] = ["a.png", "b.png"].map(|name| {
            queue
                .lock()
                .prepare_attachment(&id, name.to_owned(), &data)
                .unwrap()
        });

        queue.discard_staged([id.clone()]);
        assert!(matches!(
            queue.lock().finish_attachment(a.write()),
            Err(StoreError::UnknownSession(gone)) if gone == id
        ));
        assert_eq!(sessions_dir_entries(root.path()).len(), 1);
        assert!(matches!(
            queue.lock().finish_attachment(b.write()),
            Err(StoreError::UnknownSession(gone)) if gone == id
        ));

        assert_eq!(sessions_dir_entries(root.path()), Vec::<String>::new());
    }

    #[test]
    fn a_session_with_an_attach_in_flight_cannot_be_committed_until_it_finishes() {
        let root = tempfile::tempdir().unwrap();
        let queue = queue_on(root.path(), Arc::new(TestClock::new()));
        let id = staged_with_a_declared_image(&queue);
        let data = AttachmentData::new(png_header(4, 3));
        let prepared = prepared_image(&queue, &id, &data).unwrap();

        assert!(matches!(
            queue.commit(&id),
            Err(StoreError::Attachment(_, AttachmentError::BeingAttached(name))) if name == "queue.png"
        ));
        let write = prepared.write();
        queue.lock().finish_attachment(write).unwrap();

        queue.commit(&id).unwrap();
        assert_eq!(queue.list().len(), 1);
    }

    #[test]
    fn an_attach_whose_write_failed_can_be_tried_again() {
        let root = tempfile::tempdir().unwrap();
        let queue = queue_on(root.path(), Arc::new(TestClock::new()));
        let id = staged_with_a_declared_image(&queue);
        let data = AttachmentData::new(png_header(4, 3));
        let attachments_dir = SessionDir::sessions_dir(root.path())
            .join(format!(".staging-{id}"))
            .join("attachments");
        let writable = fs::metadata(&attachments_dir).unwrap().permissions();
        fs::set_permissions(&attachments_dir, fs::Permissions::from_mode(0o500)).unwrap();

        let failed = queue.attach(&id, "queue.png".to_owned(), &data);
        fs::set_permissions(&attachments_dir, writable).unwrap();

        assert!(matches!(failed, Err(StoreError::Storage(_))), "{failed:?}");
        queue.attach(&id, "queue.png".to_owned(), &data).unwrap();
        queue.commit(&id).unwrap();
    }
}
