use obelus_protocol::SessionSummary;

pub trait Notifier: Send + Sync {
    fn session_created(&self, session: &SessionSummary);
}

pub struct SilentNotifier;

impl Notifier for SilentNotifier {
    fn session_created(&self, _session: &SessionSummary) {}
}
