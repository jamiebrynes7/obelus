use std::sync::Mutex;

use obelus_protocol::SessionSummary;

use crate::Notifier;

#[derive(Default)]
pub struct RecordingNotifier {
    created: Mutex<Vec<SessionSummary>>,
}

impl RecordingNotifier {
    pub fn created(&self) -> Vec<SessionSummary> {
        self.created
            .lock()
            .expect("recording notifier lock poisoned")
            .clone()
    }
}

impl Notifier for RecordingNotifier {
    fn session_created(&self, session: &SessionSummary) {
        self.created
            .lock()
            .expect("recording notifier lock poisoned")
            .push(session.clone());
    }
}
