use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use anyhow::anyhow;
use futures::StreamExt;
use futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use futures::channel::oneshot;
use gpui_kit::{App, AppContext, Context, Entity, Task};
use obelus_client::{Client, ClientError, ConnectOptions, Events};
use obelus_protocol::{
    AttachmentData, AttachmentKind, ErrorCode, Event, Ruling, Session, SessionId, SessionSummary,
};

use crate::queue::SessionQueue;
use crate::queue::read_state::ReadState;

pub struct Link {
    socket: PathBuf,
    connection: Connection,
    times_connected: u64,
    queue: Entity<SessionQueue>,
    _relaying_updates: Task<()>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Connection {
    Connecting,
    Connected,
    Disconnected { reason: String },
}

enum LinkUpdate {
    Subscribed(Vec<SessionSummary>),
    Received(Event),
    Lost(ClientError),
}

struct ReceiverGone;

impl Link {
    pub fn follow(
        socket: PathBuf,
        retry_after: Duration,
        queue: Entity<SessionQueue>,
        cx: &mut App,
    ) -> io::Result<Entity<Self>> {
        let (updates, received) = mpsc::unbounded();
        let followed = socket.clone();
        thread::Builder::new()
            .name("obelusd-link".to_owned())
            .spawn(move || follow_daemon(&followed, retry_after, &updates))?;
        Ok(cx.new(|cx| Self::relay(socket, received, queue, cx)))
    }

    pub fn fetch_session(
        &self,
        id: SessionId,
    ) -> impl Future<Output = anyhow::Result<Session>> + use<> {
        self.call_off_thread("fetch", move |client| client.get(id))
    }

    pub fn fetch_attachment(
        &self,
        id: SessionId,
        name: String,
    ) -> impl Future<Output = anyhow::Result<(AttachmentKind, AttachmentData)>> + use<> {
        self.call_off_thread("attachment", move |client| client.attachment(id, name))
    }

    pub fn decide(
        &self,
        id: SessionId,
        ruling: Ruling,
    ) -> impl Future<Output = anyhow::Result<()>> + use<> {
        self.call_off_thread("decide", move |client| {
            match client.decide(id.clone(), ruling.clone()) {
                Ok(_) => Ok(()),
                Err(
                    rejection @ ClientError::RequestRejected {
                        code: ErrorCode::AlreadyDecided,
                        ..
                    },
                ) => match client.decision(id) {
                    Ok(Some(stored)) if stored.ruling == ruling => Ok(()),
                    _ => Err(rejection),
                },
                Err(error) => Err(error),
            }
        })
    }

    pub fn mark(
        &self,
        id: SessionId,
        state: ReadState,
    ) -> impl Future<Output = anyhow::Result<()>> + use<> {
        let read = state == ReadState::Read;
        self.call_off_thread("mark", move |client| client.mark(id, read))
    }

    fn call_off_thread<Reply, Call>(
        &self,
        label: &'static str,
        call: Call,
    ) -> impl Future<Output = anyhow::Result<Reply>> + use<Reply, Call>
    where
        Reply: Send + 'static,
        Call: FnOnce(&mut Client) -> Result<Reply, ClientError> + Send + 'static,
    {
        let (sender, receiver) = oneshot::channel();
        let socket = self.socket.clone();
        let spawned = thread::Builder::new()
            .name(format!("obelusd-{label}"))
            .spawn(move || {
                let replied =
                    Client::connect_with_options(ConnectOptions::default().socket(socket))
                        .and_then(|mut client| call(&mut client));
                let _ = sender.send(replied);
            });
        async move {
            spawned.map_err(|error| anyhow!("failed to start the {label} call: {error}"))?;
            Ok(receiver
                .await
                .map_err(|_| anyhow!("the {label} call stopped before it replied"))??)
        }
    }

    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    pub fn times_connected(&self) -> u64 {
        self.times_connected
    }

    fn relay(
        socket: PathBuf,
        mut received: UnboundedReceiver<LinkUpdate>,
        queue: Entity<SessionQueue>,
        cx: &mut Context<Self>,
    ) -> Self {
        let relaying_updates = cx.spawn(async move |link, cx| {
            while let Some(update) = received.next().await {
                if link.update(cx, |link, cx| link.apply(update, cx)).is_err() {
                    return;
                }
            }
        });
        Self {
            socket,
            connection: Connection::Connecting,
            times_connected: 0,
            queue,
            _relaying_updates: relaying_updates,
        }
    }

    fn apply(&mut self, update: LinkUpdate, cx: &mut Context<Self>) {
        match update {
            LinkUpdate::Subscribed(sessions) => {
                tracing::info!(sessions = sessions.len(), "subscribed to obelusd");
                self.queue.update(cx, |queue, cx| {
                    queue.replace(sessions);
                    cx.notify();
                });
                self.times_connected += 1;
                self.show(Connection::Connected, cx);
            }
            LinkUpdate::Received(event) => {
                if self.connection != Connection::Connected {
                    return;
                }
                self.queue.update(cx, |queue, cx| {
                    queue.record(event);
                    cx.notify();
                });
            }
            LinkUpdate::Lost(error) => {
                let reason = error.to_string();
                if matches!(&self.connection, Connection::Disconnected { reason: shown } if *shown == reason)
                {
                    return;
                }
                tracing::warn!(%reason, "lost the connection to obelusd");
                self.show(Connection::Disconnected { reason }, cx);
            }
        }
    }

    fn show(&mut self, connection: Connection, cx: &mut Context<Self>) {
        self.connection = connection;
        cx.notify();
    }
}

fn follow_daemon(socket: &Path, retry_after: Duration, updates: &UnboundedSender<LinkUpdate>) {
    while let Ok(lost) = follow_one_connection(socket, updates) {
        if updates.unbounded_send(LinkUpdate::Lost(lost)).is_err() {
            return;
        }
        thread::sleep(retry_after);
    }
}

fn follow_one_connection(
    socket: &Path,
    updates: &UnboundedSender<LinkUpdate>,
) -> Result<ClientError, ReceiverGone> {
    let (sessions, events) =
        match Client::connect_with_options(ConnectOptions::default().socket(socket))
            .and_then(Client::subscribe)
        {
            Ok(subscription) => subscription,
            Err(error) => return Ok(error),
        };
    updates
        .unbounded_send(LinkUpdate::Subscribed(sessions))
        .map_err(|_| ReceiverGone)?;
    forward_events(events, updates)
}

fn forward_events(
    mut events: Events,
    updates: &UnboundedSender<LinkUpdate>,
) -> Result<ClientError, ReceiverGone> {
    loop {
        match events.receive() {
            Ok(event) => updates
                .unbounded_send(LinkUpdate::Received(event))
                .map_err(|_| ReceiverGone)?,
            Err(error) => return Ok(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;
    use obelus_protocol::Verdict;
    use obelus_protocol::test_support::{
        annotate_decision, annotate_filing, annotate_session, decided, session_id, summary,
    };
    use obelusd::test_support::TestDaemon;

    use super::*;
    use crate::dock::follow_pending_count;
    use crate::dock::recorded_dock::{RecordedDock, badges};

    fn session(id: &str) -> SessionSummary {
        summary(
            id,
            "2026-11-29T10:00:00Z",
            annotate_filing(&format!("Title of {id}"), "/a"),
        )
    }

    fn queued_ids(queue: &Entity<SessionQueue>, cx: &mut TestAppContext) -> Vec<String> {
        queue.read_with(cx, |queue, _| {
            queue
                .pending_groups()
                .into_iter()
                .flat_map(|group| group.newest_first)
                .map(|session| session.metadata.id.as_str().to_owned())
                .collect()
        })
    }

    #[gpui_kit::test]
    fn a_resubscribe_replaces_the_state_of_the_queue_it_was_given(cx: &mut TestAppContext) {
        let queue = cx.new(|_| SessionQueue::default());
        let (updates, received) = mpsc::unbounded();
        let link = cx.new(|cx| Link::relay(PathBuf::new(), received, queue.clone(), cx));

        updates
            .unbounded_send(LinkUpdate::Subscribed(vec![session("ob-aaaaa1")]))
            .unwrap();
        updates
            .unbounded_send(LinkUpdate::Lost(ClientError::Disconnected))
            .unwrap();
        cx.run_until_parked();

        assert!(matches!(
            link.read_with(cx, |link, _| link.connection().clone()),
            Connection::Disconnected { .. }
        ));
        assert_eq!(queued_ids(&queue, cx), ["ob-aaaaa1"]);

        updates
            .unbounded_send(LinkUpdate::Subscribed(vec![session("ob-bbbbb1")]))
            .unwrap();
        cx.run_until_parked();

        assert_eq!(
            link.read_with(cx, |link, _| link.connection().clone()),
            Connection::Connected
        );
        assert_eq!(queued_ids(&queue, cx), ["ob-bbbbb1"]);
        assert_eq!(link.read_with(cx, |link, _| link.times_connected()), 2);
    }

    #[gpui_kit::test]
    fn events_received_while_disconnected_leave_the_queue_alone(cx: &mut TestAppContext) {
        let queue = cx.new(|_| SessionQueue::default());
        let (updates, received) = mpsc::unbounded();
        let _link = cx.new(|cx| Link::relay(PathBuf::new(), received, queue.clone(), cx));

        updates
            .unbounded_send(LinkUpdate::Subscribed(vec![session("ob-aaaaa1")]))
            .unwrap();
        updates
            .unbounded_send(LinkUpdate::Lost(ClientError::Disconnected))
            .unwrap();
        updates
            .unbounded_send(LinkUpdate::Received(Event::Created {
                session: session("ob-bbbbb1"),
            }))
            .unwrap();
        cx.run_until_parked();

        assert_eq!(queued_ids(&queue, cx), ["ob-aaaaa1"]);
    }

    #[gpui_kit::test]
    fn the_dock_badge_follows_the_pending_count_through_subscriptions_and_created_sessions(
        cx: &mut TestAppContext,
    ) {
        let queue = cx.new(|_| SessionQueue::default());
        let dock = RecordedDock::default();
        let _following = cx.update(|cx| follow_pending_count(&queue, dock.clone(), cx));
        let (updates, received) = mpsc::unbounded();
        let _link = cx.new(|cx| Link::relay(PathBuf::new(), received, queue.clone(), cx));

        for update in [
            LinkUpdate::Subscribed(vec![session("ob-aaaaa1")]),
            LinkUpdate::Received(Event::Created {
                session: session("ob-bbbbb1"),
            }),
            LinkUpdate::Subscribed(vec![session("ob-ccccc1")]),
            LinkUpdate::Subscribed(vec![session("ob-ddddd1")]),
            LinkUpdate::Subscribed(Vec::new()),
        ] {
            updates.unbounded_send(update).unwrap();
            cx.run_until_parked();
        }

        assert_eq!(
            dock.shown(),
            badges(&[None, Some("1"), Some("2"), Some("1"), None])
        );
    }

    #[gpui_kit::test]
    fn a_decided_event_takes_the_session_off_the_badge(cx: &mut TestAppContext) {
        let queue = cx.new(|_| SessionQueue::default());
        let dock = RecordedDock::default();
        let _following = cx.update(|cx| follow_pending_count(&queue, dock.clone(), cx));
        let (updates, received) = mpsc::unbounded();
        let _link = cx.new(|cx| Link::relay(PathBuf::new(), received, queue.clone(), cx));

        for update in [
            LinkUpdate::Subscribed(vec![session("ob-aaaaa1"), session("ob-bbbbb1")]),
            LinkUpdate::Received(Event::Decided {
                session: decided(
                    session("ob-aaaaa1"),
                    annotate_decision("2026-11-29T12:00:00Z"),
                ),
            }),
            LinkUpdate::Received(Event::Decided {
                session: decided(
                    session("ob-bbbbb1"),
                    annotate_decision("2026-11-29T12:00:00Z"),
                ),
            }),
        ] {
            updates.unbounded_send(update).unwrap();
            cx.run_until_parked();
        }

        assert_eq!(dock.shown(), badges(&[None, Some("2"), Some("1"), None]));
        assert_eq!(queued_ids(&queue, cx), Vec::<String>::new());
    }

    fn approval() -> Ruling {
        Ruling {
            verdict: Verdict::Approved,
            comment: None,
            annotations: Vec::new(),
        }
    }

    fn link_to(daemon: &TestDaemon, cx: &mut TestAppContext) -> Entity<Link> {
        let queue = cx.new(|_| SessionQueue::default());
        let (_updates, received) = mpsc::unbounded();
        cx.new(|cx| Link::relay(daemon.home().socket(), received, queue, cx))
    }

    #[gpui_kit::test]
    fn deciding_a_session_already_decided_with_the_same_ruling_counts_as_recorded(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let mut client =
            Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
                .unwrap();
        let id = client.create(annotate_session("Spec", "/a")).unwrap();
        let recorded = client.decide(id.clone(), approval()).unwrap();
        let link = link_to(&daemon, cx);

        let decided = link.read_with(cx, |link, _| link.decide(id.clone(), approval()));

        assert!(futures::executor::block_on(decided).is_ok());
        assert_eq!(client.decision(id).unwrap(), Some(recorded));
    }

    #[gpui_kit::test]
    fn deciding_a_session_already_decided_with_another_ruling_fails(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let mut client =
            Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
                .unwrap();
        let id = client.create(annotate_session("Spec", "/a")).unwrap();
        let recorded = client.decide(id.clone(), approval()).unwrap();
        let link = link_to(&daemon, cx);
        let dismissal = Ruling {
            verdict: Verdict::Dismissed,
            ..approval()
        };

        let decided = link.read_with(cx, |link, _| link.decide(id.clone(), dismissal));

        let error = futures::executor::block_on(decided).unwrap_err();
        assert!(
            matches!(
                error.downcast_ref::<ClientError>(),
                Some(ClientError::RequestRejected {
                    code: ErrorCode::AlreadyDecided,
                    ..
                })
            ),
            "{error}"
        );
        assert_eq!(client.decision(id).unwrap(), Some(recorded));
    }

    #[gpui_kit::test]
    fn deciding_a_session_the_daemon_does_not_know_fails(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let link = link_to(&daemon, cx);

        let decided = link.read_with(cx, |link, _| {
            link.decide(session_id("ob-zzzzz9"), approval())
        });

        let error = futures::executor::block_on(decided).unwrap_err();
        assert!(error.to_string().contains("ob-zzzzz9"), "{error}");
    }

    #[gpui_kit::test]
    fn marking_a_decided_session_fails_with_the_daemons_refusal(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let mut client =
            Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
                .unwrap();
        let id = client.create(annotate_session("Spec", "/a")).unwrap();
        client.decide(id.clone(), approval()).unwrap();
        let link = link_to(&daemon, cx);

        let marked = link.read_with(cx, |link, _| link.mark(id, ReadState::Read));

        let error = futures::executor::block_on(marked).unwrap_err();
        assert!(
            matches!(
                error.downcast_ref::<ClientError>(),
                Some(ClientError::RequestRejected {
                    code: ErrorCode::AlreadyDecided,
                    ..
                })
            ),
            "{error}"
        );
    }
}
