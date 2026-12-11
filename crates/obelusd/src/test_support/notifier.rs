use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use obelus_protocol::{SessionId, SessionSummary};

use crate::Notifier;

const DELIVERY_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct RecordingNotifier {
    recorded: Mutex<Recorded>,
    delivered: Condvar,
}

#[derive(Default)]
struct Recorded {
    created: Vec<SessionSummary>,
    decided: Vec<SessionSummary>,
    pruned: Vec<SessionId>,
}

impl RecordingNotifier {
    pub fn wait_for_created(&self, count: usize) -> Vec<SessionSummary> {
        self.wait_for(count, "created", |recorded| &recorded.created)
    }

    pub fn wait_for_decided(&self, count: usize) -> Vec<SessionSummary> {
        self.wait_for(count, "decided", |recorded| &recorded.decided)
    }

    pub fn wait_for_pruned(&self, count: usize) -> Vec<SessionId> {
        self.wait_for(count, "pruned", |recorded| &recorded.pruned)
    }

    fn wait_for<T: Clone>(
        &self,
        count: usize,
        kind: &str,
        notifications: impl Fn(&Recorded) -> &Vec<T>,
    ) -> Vec<T> {
        let (recorded, timeout) = self
            .delivered
            .wait_timeout_while(self.lock(), DELIVERY_TIMEOUT, |recorded| {
                notifications(recorded).len() < count
            })
            .expect("recording notifier lock poisoned");
        let notified = notifications(&recorded);
        assert!(
            !timeout.timed_out(),
            "expected {count} {kind} notifications within {DELIVERY_TIMEOUT:?}, got {}",
            notified.len()
        );
        notified.clone()
    }

    fn lock(&self) -> MutexGuard<'_, Recorded> {
        self.recorded
            .lock()
            .expect("recording notifier lock poisoned")
    }
}

impl Notifier for RecordingNotifier {
    fn session_created(&self, session: &SessionSummary) {
        self.lock().created.push(session.clone());
        self.delivered.notify_all();
    }

    fn session_decided(&self, session: &SessionSummary) {
        self.lock().decided.push(session.clone());
        self.delivered.notify_all();
    }

    fn session_pruned(&self, id: &SessionId) {
        self.lock().pruned.push(id.clone());
        self.delivered.notify_all();
    }
}
