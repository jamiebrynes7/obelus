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
        self.lock().attach(id, name, data)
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
        self.lock().attachment(id, name)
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
    use jiff::{SignedDuration, Timestamp};
    use obelus_protocol::Home;
    use obelus_protocol::test_support::{annotate_decision, annotate_session};
    use tokio::sync::broadcast::error::TryRecvError;

    use super::*;
    use crate::instance::Instance;
    use crate::test_support::TestClock;

    const RETENTION: Duration = Duration::from_secs(30 * 24 * 60 * 60);

    fn published_id(filed: Created) -> SessionId {
        match filed {
            Created::Published(session) => session.metadata.id,
            Created::Staged(id) => panic!("{id} was staged rather than published"),
        }
    }

    fn queue_on(root: &std::path::Path, clock: Arc<TestClock>) -> Queue {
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
}
