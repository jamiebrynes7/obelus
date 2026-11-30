use std::io;
use std::sync::{Arc, Mutex, MutexGuard};

use obelus_protocol::{Event, NewSession, Session, SessionId, SessionMetadata, SessionSummary};
use tokio::sync::broadcast;

use crate::clock::Clock;
use crate::store::Store;

const EVENT_BACKLOG: usize = 256;

#[derive(Debug, thiserror::Error)]
pub enum QueueError {
    #[error("unknown session {0}")]
    UnknownSession(SessionId),
    #[error(transparent)]
    Storage(#[from] io::Error),
}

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

    pub fn create(&self, new_session: NewSession) -> Result<SessionMetadata, QueueError> {
        let mut store = self.lock();
        let metadata = store.create(new_session, self.clock.now())?;
        let _undelivered_without_subscribers = self.events.send(Event::Created {
            session: SessionSummary {
                metadata: metadata.clone(),
            },
        });
        Ok(metadata)
    }

    pub fn get(&self, id: &SessionId) -> Result<Session, QueueError> {
        self.lock()
            .get(id)?
            .ok_or_else(|| QueueError::UnknownSession(id.clone()))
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
