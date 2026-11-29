use std::io;
use std::sync::{Mutex, MutexGuard};

use jiff::Timestamp;
use obelus_protocol::{Event, NewSession, Session, SessionId, SessionMetadata, SessionSummary};
use tokio::sync::broadcast;

use crate::store::Store;

const EVENT_BACKLOG: usize = 256;

pub struct Queue {
    store: Mutex<Store>,
    events: broadcast::Sender<Event>,
}

impl Queue {
    pub fn new(store: Store) -> Self {
        Self {
            store: Mutex::new(store),
            events: broadcast::Sender::new(EVENT_BACKLOG),
        }
    }

    pub fn create(&self, new_session: NewSession) -> io::Result<SessionMetadata> {
        let mut store = self.lock();
        let metadata = store.create(new_session, Timestamp::now())?;
        let _undelivered_without_subscribers = self.events.send(Event::Created {
            session: SessionSummary {
                metadata: metadata.clone(),
            },
        });
        Ok(metadata)
    }

    pub fn get(&self, id: &SessionId) -> io::Result<Option<Session>> {
        self.lock().get(id)
    }

    pub fn list(&self) -> Vec<SessionSummary> {
        self.lock().list()
    }

    pub fn subscribe(&self) -> (Vec<SessionSummary>, broadcast::Receiver<Event>) {
        let store = self.lock();
        (store.list(), self.events.subscribe())
    }

    fn lock(&self) -> MutexGuard<'_, Store> {
        self.store.lock().expect("store lock poisoned")
    }
}
