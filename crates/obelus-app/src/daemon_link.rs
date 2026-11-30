use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use futures::StreamExt;
use futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use gpui_kit::{App, AppContext, Context, Entity, Task};
use obelus_client::{Client, ClientError, Events};
use obelus_protocol::{Event, SessionSummary};

use crate::pending_sessions::PendingSessions;

pub struct DaemonLink {
    state: LinkState,
    _relaying_updates: Task<()>,
}

pub enum LinkState {
    Connecting,
    Connected(PendingSessions),
    Disconnected { reason: String },
}

enum LinkUpdate {
    Subscribed(Vec<SessionSummary>),
    Received(Event),
    Lost(ClientError),
}

struct ReceiverGone;

impl DaemonLink {
    pub fn follow(
        socket: PathBuf,
        retry_after: Duration,
        cx: &mut App,
    ) -> io::Result<Entity<Self>> {
        let (updates, received) = mpsc::unbounded();
        thread::Builder::new()
            .name("obelusd-link".to_owned())
            .spawn(move || follow_daemon(&socket, retry_after, &updates))?;
        Ok(cx.new(|cx| Self::relay(received, cx)))
    }

    pub fn state(&self) -> &LinkState {
        &self.state
    }

    fn relay(mut received: UnboundedReceiver<LinkUpdate>, cx: &mut Context<Self>) -> Self {
        let relaying_updates = cx.spawn(async move |link, cx| {
            while let Some(update) = received.next().await {
                let applied = link.update(cx, |link, cx| {
                    if link.state.apply(update) {
                        cx.notify();
                    }
                });
                if applied.is_err() {
                    return;
                }
            }
        });
        Self {
            state: LinkState::Connecting,
            _relaying_updates: relaying_updates,
        }
    }
}

impl LinkState {
    fn apply(&mut self, update: LinkUpdate) -> bool {
        match update {
            LinkUpdate::Subscribed(sessions) => {
                tracing::info!(pending = sessions.len(), "subscribed to obelusd");
                *self = Self::Connected(PendingSessions::new(sessions));
                true
            }
            LinkUpdate::Received(event) => match self {
                Self::Connected(pending) => {
                    pending.record(event);
                    true
                }
                Self::Connecting | Self::Disconnected { .. } => false,
            },
            LinkUpdate::Lost(error) => {
                let reason = error.to_string();
                if matches!(self, Self::Disconnected { reason: shown } if *shown == reason) {
                    return false;
                }
                tracing::warn!(%reason, "lost the connection to obelusd");
                *self = Self::Disconnected { reason };
                true
            }
        }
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
