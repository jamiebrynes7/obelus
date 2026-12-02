use std::sync::{Arc, Mutex, MutexGuard};

use obelus_protocol::{
    Decision, Event, NewSession, Ruling, Session, SessionId, SessionMetadata, SessionSummary,
};
use tokio::sync::broadcast;

use crate::clock::Clock;
use crate::store::{Store, StoreError};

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

    pub fn create(&self, new_session: NewSession) -> Result<SessionMetadata, StoreError> {
        let mut store = self.lock();
        let session = store.create(new_session, self.clock.now())?;
        let metadata = session.metadata.clone();
        let _undelivered_without_subscribers = self.events.send(Event::Created { session });
        Ok(metadata)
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
