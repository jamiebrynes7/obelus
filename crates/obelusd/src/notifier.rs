use std::sync::Arc;

use obelus_protocol::{Event, SessionSummary};
use tokio::sync::broadcast::{self, error::RecvError};

pub trait Notifier: Send + Sync {
    fn session_created(&self, session: &SessionSummary);
}

pub struct SilentNotifier;

impl Notifier for SilentNotifier {
    fn session_created(&self, _session: &SessionSummary) {}
}

impl dyn Notifier {
    pub fn subscribe_to(self: Arc<Self>, events: broadcast::Receiver<Event>) {
        tokio::spawn(self.notify_until_closed(events));
    }

    async fn notify_until_closed(self: Arc<Self>, mut events: broadcast::Receiver<Event>) {
        loop {
            match events.recv().await {
                Ok(Event::Created { session }) => Arc::clone(&self).notify_created(session).await,
                Ok(Event::Decided { .. } | Event::Pruned { .. }) => {}
                Err(RecvError::Lagged(missed)) => {
                    tracing::warn!(
                        missed,
                        "notifier fell behind, skipping created notifications"
                    );
                }
                Err(RecvError::Closed) => return,
            }
        }
    }

    async fn notify_created(self: Arc<Self>, session: SessionSummary) {
        let id = session.metadata.id.clone();
        let notified = tokio::task::spawn_blocking(move || self.session_created(&session)).await;
        if let Err(error) = notified {
            tracing::error!(session = %id, %error, "notifier failed on a created session");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
    use std::sync::{Mutex, OnceLock, Weak};
    use std::thread;
    use std::time::Duration;

    use obelus_protocol::Home;
    use obelus_protocol::SessionMetadata;
    use obelus_protocol::test_support::annotate_session;
    use tempfile::TempDir;
    use tokio::runtime::Runtime;

    use super::*;
    use crate::clock::SystemClock;
    use crate::instance::Instance;
    use crate::queue::Queue;
    use crate::store::{Created, Store};

    const PATIENCE: Duration = Duration::from_secs(5);

    struct NotifiedQueue {
        queue: Arc<Queue>,
        notifying: Option<Runtime>,
        _root: TempDir,
    }

    impl Drop for NotifiedQueue {
        fn drop(&mut self) {
            if let Some(runtime) = self.notifying.take() {
                runtime.shutdown_background();
            }
        }
    }

    fn queue_notifying(notifier: Arc<dyn Notifier>) -> NotifiedQueue {
        let root = tempfile::tempdir().unwrap();
        let queue = Arc::new(Queue::new(
            Store::open(Arc::new(Instance::claim(&Home::new(root.path())).unwrap())).unwrap(),
            Arc::new(SystemClock),
        ));
        let runtime = Runtime::new().unwrap();
        let _context = runtime.enter();
        notifier.subscribe_to(queue.events());
        NotifiedQueue {
            queue,
            notifying: Some(runtime),
            _root: root,
        }
    }

    fn create_without_hanging(queue: &Arc<Queue>, title: &str) -> SessionMetadata {
        let (replied, reply) = mpsc::channel();
        let queue = Arc::clone(queue);
        let new_session = annotate_session(title, "/repo");
        thread::spawn(move || {
            let created = match queue
                .create(new_session)
                .expect("create stores the session")
            {
                Created::Published(session) => session.metadata,
                Created::Staged(id) => panic!("{id} was staged rather than published"),
            };
            replied.send(created)
        });
        match reply.recv_timeout(PATIENCE) {
            Ok(created) => created,
            Err(RecvTimeoutError::Timeout) => panic!("create did not reply within {PATIENCE:?}"),
            Err(RecvTimeoutError::Disconnected) => panic!("create panicked before replying"),
        }
    }

    struct CallsBackIntoTheQueue {
        queue: OnceLock<Weak<Queue>>,
        read_back: Mutex<Sender<SessionSummary>>,
    }

    impl Notifier for CallsBackIntoTheQueue {
        fn session_created(&self, session: &SessionSummary) {
            let queue = self.queue.get().and_then(Weak::upgrade).unwrap();
            let stored = queue.get(&session.metadata.id).unwrap().summary;
            self.read_back.lock().unwrap().send(stored).unwrap();
        }
    }

    #[test]
    fn a_notifier_that_calls_back_into_the_queue_does_not_hold_up_create() {
        let (read_back, read_backs) = mpsc::channel();
        let notifier = Arc::new(CallsBackIntoTheQueue {
            queue: OnceLock::new(),
            read_back: Mutex::new(read_back),
        });
        let notified = queue_notifying(Arc::clone(&notifier) as _);
        let queue = &notified.queue;
        notifier.queue.set(Arc::downgrade(queue)).unwrap();

        let created = create_without_hanging(queue, "Spec");

        assert_eq!(
            read_backs.recv_timeout(PATIENCE).unwrap(),
            SessionSummary {
                metadata: created,
                diff_stat: None,
                decision: None,
            }
        );
    }

    struct GatedNotifier {
        gate: Mutex<Receiver<()>>,
    }

    impl Notifier for GatedNotifier {
        fn session_created(&self, _session: &SessionSummary) {
            let _released_or_abandoned = self.gate.lock().unwrap().recv();
        }
    }

    #[test]
    fn a_slow_notifier_does_not_delay_the_create_reply() {
        let (_release, gate) = mpsc::channel::<()>();
        let notified = queue_notifying(Arc::new(GatedNotifier {
            gate: Mutex::new(gate),
        }));
        let queue = &notified.queue;

        let first = create_without_hanging(queue, "First");
        let second = create_without_hanging(queue, "Second");

        let listed: BTreeSet<_> = queue
            .list()
            .into_iter()
            .map(|session| session.metadata.id)
            .collect();
        assert_eq!(listed, BTreeSet::from([first.id, second.id]));
    }

    struct PanicsOnFirstNotifier {
        notified: Mutex<Sender<SessionSummary>>,
        called_before: AtomicBool,
    }

    impl Notifier for PanicsOnFirstNotifier {
        fn session_created(&self, session: &SessionSummary) {
            let called_before = self.called_before.swap(true, Ordering::SeqCst);
            assert!(called_before, "notifier failed on its first session");
            self.notified.lock().unwrap().send(session.clone()).unwrap();
        }
    }

    #[test]
    fn a_panicking_notifier_neither_fails_create_nor_stops_later_notifications() {
        let (notified, notifications) = mpsc::channel();
        let notified = queue_notifying(Arc::new(PanicsOnFirstNotifier {
            notified: Mutex::new(notified),
            called_before: AtomicBool::new(false),
        }));
        let queue = &notified.queue;

        let panicked_on = create_without_hanging(queue, "First");
        let delivered = create_without_hanging(queue, "Second");

        assert_eq!(
            queue.get(&panicked_on.id).unwrap().summary.metadata,
            panicked_on
        );
        assert_eq!(
            notifications.recv_timeout(PATIENCE).unwrap(),
            SessionSummary {
                metadata: delivered,
                diff_stat: None,
                decision: None,
            }
        );
    }
}
