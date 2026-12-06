mod handler;
mod reader;

use std::io;
use std::sync::Arc;

use obelus_protocol::{
    ClientHello, DaemonHello, ErrorCode, Event, MAX_REQUEST_BYTES, PROTOCOL_VERSION, Request,
    Response, VersionMismatch,
};
use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::broadcast;

use crate::queue::Queue;
use handler::{Reply, StagedByThisConnection, handle};
use reader::{Incoming, read_message};

const MAX_HELLO_BYTES: usize = 1024;
const NOT_UTF8: &str = "message is not valid UTF-8";

pub async fn serve(stream: UnixStream, queue: Arc<Queue>) -> io::Result<()> {
    let mut staged = StagedByThisConnection::new();
    let served = converse(stream, &queue, &mut staged).await;
    discard_uncommitted(queue, staged).await;
    served
}

async fn discard_uncommitted(queue: Arc<Queue>, staged: StagedByThisConnection) {
    if staged.is_empty() {
        return;
    }
    let discarded = tokio::task::spawn_blocking(move || queue.discard_staged(staged)).await;
    if let Err(error) = discarded {
        tracing::error!(%error, "discarding the sessions a closed connection staged failed");
    }
}

async fn converse(
    stream: UnixStream,
    queue: &Arc<Queue>,
    staged: &mut StagedByThisConnection,
) -> io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);

    let reply = match read_message(&mut reader, MAX_HELLO_BYTES).await? {
        Incoming::Closed => return Ok(()),
        Incoming::Message(hello) => reply_to_hello(&hello),
        Incoming::NotUtf8 => DaemonHello::Error {
            code: ErrorCode::MalformedRequest,
            message: format!("expected hello: {NOT_UTF8}"),
        },
        Incoming::TooLarge => DaemonHello::Error {
            code: ErrorCode::RequestTooLarge,
            message: format!("hello exceeds the {MAX_HELLO_BYTES} byte limit"),
        },
    };
    let accepted = matches!(reply, DaemonHello::Hello { .. });
    send(&mut writer, &reply).await?;
    if !accepted {
        return Ok(());
    }

    loop {
        let response = match read_message(&mut reader, MAX_REQUEST_BYTES).await? {
            Incoming::Closed => return Ok(()),
            Incoming::TooLarge => {
                return send(
                    &mut writer,
                    &Response::Error {
                        code: ErrorCode::RequestTooLarge,
                        message: too_large(),
                    },
                )
                .await;
            }
            Incoming::NotUtf8 => Response::Error {
                code: ErrorCode::MalformedRequest,
                message: format!("malformed request: {NOT_UTF8}"),
            },
            Incoming::Message(line) => match serde_json::from_str::<Request>(&line) {
                Ok(request) => match handle(request, queue, staged)
                    .await
                    .map_err(io::Error::other)?
                {
                    Reply::Once(response) => *response,
                    Reply::Stream { sessions, events } => {
                        send(&mut writer, &Response::Subscribed { sessions }).await?;
                        return stream_events(reader, writer, events).await;
                    }
                },
                Err(error) => Response::Error {
                    code: ErrorCode::MalformedRequest,
                    message: format!("malformed request: {error}"),
                },
            },
        };
        send(&mut writer, &response).await?;
    }
}

fn reply_to_hello(hello: &str) -> DaemonHello {
    match serde_json::from_str::<ClientHello>(hello) {
        Ok(ClientHello::Hello { version }) if version == PROTOCOL_VERSION => DaemonHello::Hello {
            version: PROTOCOL_VERSION,
        },
        Ok(ClientHello::Hello { version }) => DaemonHello::VersionMismatch(VersionMismatch {
            client: version,
            daemon: PROTOCOL_VERSION,
        }),
        Err(error) => DaemonHello::Error {
            code: ErrorCode::MalformedRequest,
            message: format!("expected hello: {error}"),
        },
    }
}

fn too_large() -> String {
    format!("request exceeds the {MAX_REQUEST_BYTES} byte limit")
}

async fn stream_events(
    mut reader: BufReader<OwnedReadHalf>,
    mut writer: OwnedWriteHalf,
    mut events: broadcast::Receiver<Event>,
) -> io::Result<()> {
    let mut unexpected_input = [0; 1];
    loop {
        tokio::select! {
            event = events.recv() => match event {
                Ok(event) => send(&mut writer, &event).await?,
                Err(broadcast::error::RecvError::Lagged(missed)) => {
                    tracing::warn!(missed, "closing a subscriber that fell behind the event stream");
                    return Ok(());
                }
                Err(broadcast::error::RecvError::Closed) => return Ok(()),
            },
            read = reader.read(&mut unexpected_input) => {
                if read? > 0 {
                    tracing::warn!("closing a subscriber that sent a request after subscribing");
                }
                return Ok(());
            }
        }
    }
}

async fn send(writer: &mut OwnedWriteHalf, message: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(message).map_err(io::Error::other)?;
    line.push(b'\n');
    writer.write_all(&line).await
}
