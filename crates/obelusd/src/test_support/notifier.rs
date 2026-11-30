use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use obelus_protocol::SessionSummary;

use crate::Notifier;

const DELIVERY_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct RecordingNotifier {
    created: Mutex<Vec<SessionSummary>>,
    delivered: Condvar,
}

impl RecordingNotifier {
    pub fn wait_for_created(&self, count: usize) -> Vec<SessionSummary> {
        let (created, timeout) = self
            .delivered
            .wait_timeout_while(self.lock(), DELIVERY_TIMEOUT, |created| {
                created.len() < count
            })
            .expect("recording notifier lock poisoned");
        assert!(
            !timeout.timed_out(),
            "expected {count} created notifications within {DELIVERY_TIMEOUT:?}, got {}",
            created.len()
        );
        created.clone()
    }

    fn lock(&self) -> MutexGuard<'_, Vec<SessionSummary>> {
        self.created
            .lock()
            .expect("recording notifier lock poisoned")
    }
}

impl Notifier for RecordingNotifier {
    fn session_created(&self, session: &SessionSummary) {
        self.lock().push(session.clone());
        self.delivered.notify_all();
    }
}
