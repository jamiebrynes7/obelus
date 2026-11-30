use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use futures::StreamExt;
use futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use gpui_kit::{App, AppContext, Context, Entity, Task};
use obelus_client::{Client, ClientError, Events};
use obelus_protocol::{Event, SessionSummary};

use crate::queue::SessionQueue;

pub struct Link {
    connection: Connection,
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
        thread::Builder::new()
            .name("obelusd-link".to_owned())
            .spawn(move || follow_daemon(&socket, retry_after, &updates))?;
        Ok(cx.new(|cx| Self::relay(received, queue, cx)))
    }

    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    fn relay(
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
            connection: Connection::Connecting,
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
    let (sessions, events) = match Client::connect(socket).and_then(Client::subscribe) {
        Ok(subscription) => subscription,
        Err(error) => return Ok(error),
    };
    updates
        .unbounded_send(LinkUpdate::Subscribed(sessions))
        .map_err(|_| ReceiverGone)?;
    relay(events, updates)
}

fn relay(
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
    use obelus_protocol::test_support::{annotate_filing, summary};

    use super::*;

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
        let link = cx.new(|cx| Link::relay(received, queue.clone(), cx));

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
    }

    #[gpui_kit::test]
    fn events_received_while_disconnected_leave_the_queue_alone(cx: &mut TestAppContext) {
        let queue = cx.new(|_| SessionQueue::default());
        let (updates, received) = mpsc::unbounded();
        let _link = cx.new(|cx| Link::relay(received, queue.clone(), cx));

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
}
