use std::convert::Infallible;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use obelus_protocol::{
    ClientHello, DaemonHello, Event, Home, MAX_REQUEST_BYTES, PROTOCOL_VERSION, Request, Response,
    SessionSummary, VersionMismatch,
};
use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::broadcast;

use crate::instance_lock::{AcquireError, InstanceLock};
use crate::message_reader::{Incoming, read_message};
use crate::owner_only_dir::create_owner_only_dir;
use crate::queue::Queue;
use crate::store::Store;

const ACCEPT_RETRY_DELAY: Duration = Duration::from_millis(100);
const MAX_HELLO_BYTES: usize = 1024;
const NOT_UTF8: &str = "message is not valid UTF-8";

pub struct Daemon {
    _instance: InstanceLock,
    listener: UnixListener,
    queue: Arc<Queue>,
}

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("failed to create {}: {source}", root.display())]
    CreateRoot {
        root: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to lock {}: {source}", path.display())]
    Lock {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to open the store at {}: {source}", root.display())]
    OpenStore {
        root: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("obelusd is already running on {}", socket.display())]
    AlreadyRunning { socket: PathBuf },
    #[error("failed to listen on {}: {source}", socket.display())]
    Bind {
        socket: PathBuf,
        #[source]
        source: io::Error,
    },
}

impl Daemon {
    pub fn start(home: &Home) -> Result<Self, StartError> {
        create_owner_only_dir(home.root()).map_err(|source| StartError::CreateRoot {
            root: home.root().to_path_buf(),
            source,
        })?;
        let instance = InstanceLock::acquire(home.root()).map_err(|error| match error {
            AcquireError::HeldElsewhere => StartError::AlreadyRunning {
                socket: home.socket(),
            },
            AcquireError::Io { path, source } => StartError::Lock { path, source },
        })?;
        let store = Store::open(home.root()).map_err(|source| StartError::OpenStore {
            root: home.root().to_path_buf(),
            source,
        })?;
        let listener = replace_stale_socket_and_bind(&instance, home.socket())?;
        Ok(Self {
            _instance: instance,
            listener,
            queue: Arc::new(Queue::new(store)),
        })
    }

    pub async fn serve(self) -> Infallible {
        loop {
            match self.listener.accept().await {
                Ok((stream, _)) => {
                    let queue = Arc::clone(&self.queue);
                    tokio::spawn(async move {
                        if let Err(error) = serve_connection(stream, queue).await {
                            eprintln!("connection failed: {error}");
                        }
                    });
                }
                Err(error) => {
                    eprintln!("failed to accept a connection: {error}");
                    tokio::time::sleep(ACCEPT_RETRY_DELAY).await;
                }
            }
        }
    }
}

fn replace_stale_socket_and_bind(
    _held: &InstanceLock,
    socket: PathBuf,
) -> Result<UnixListener, StartError> {
    match std::fs::remove_file(&socket) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(source) => return Err(StartError::Bind { socket, source }),
    }
    UnixListener::bind(&socket).map_err(|source| StartError::Bind { socket, source })
}

async fn serve_connection(stream: UnixStream, queue: Arc<Queue>) -> io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);

    let reply = match read_message(&mut reader, MAX_HELLO_BYTES).await? {
        Incoming::Closed => return Ok(()),
        Incoming::Message(hello) => reply_to_hello(&hello),
        Incoming::NotUtf8 => DaemonHello::Error {
            message: format!("expected hello: {NOT_UTF8}"),
        },
        Incoming::TooLarge => DaemonHello::Error {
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
                        message: too_large(),
                    },
                )
                .await;
            }
            Incoming::NotUtf8 => Response::Error {
                message: format!("malformed request: {NOT_UTF8}"),
            },
            Incoming::Message(line) => match serde_json::from_str::<Request>(&line) {
                Ok(request) => {
                    let queue = Arc::clone(&queue);
                    let reply = tokio::task::spawn_blocking(move || respond(request, &queue))
                        .await
                        .map_err(io::Error::other)?;
                    match reply {
                        Reply::Once(response) => response,
                        Reply::Stream { sessions, events } => {
                            send(&mut writer, &Response::Subscribed { sessions }).await?;
                            return stream_events(reader, writer, events).await;
                        }
                    }
                }
                Err(error) => Response::Error {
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
                    eprintln!("closing a subscriber that fell {missed} events behind");
                    return Ok(());
                }
                Err(broadcast::error::RecvError::Closed) => return Ok(()),
            },
            read = reader.read(&mut unexpected_input) => {
                if read? > 0 {
                    eprintln!("closing a subscriber that sent a request after subscribing");
                }
                return Ok(());
            }
        }
    }
}

enum Reply {
    Once(Response),
    Stream {
        sessions: Vec<SessionSummary>,
        events: broadcast::Receiver<Event>,
    },
}

fn respond(request: Request, queue: &Queue) -> Reply {
    let response = match request {
        Request::Create(new_session) => match queue.create(new_session) {
            Ok(metadata) => Response::Created { id: metadata.id },
            Err(error) => storage_failure("failed to store session", &error),
        },
        Request::Get { id } => match queue.get(&id) {
            Ok(Some(session)) => Response::Session { session },
            Ok(None) => Response::Error {
                message: format!("unknown session {id}"),
            },
            Err(error) => storage_failure(&format!("failed to read session {id}"), &error),
        },
        Request::List => Response::Sessions {
            sessions: queue.list(),
        },
        Request::Subscribe => {
            let (sessions, events) = queue.subscribe();
            return Reply::Stream { sessions, events };
        }
    };
    Reply::Once(response)
}

fn storage_failure(context: &str, error: &io::Error) -> Response {
    let message = format!("{context}: {error}");
    eprintln!("{message}");
    Response::Error { message }
}

async fn send(writer: &mut OwnedWriteHalf, message: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(message).map_err(io::Error::other)?;
    line.push(b'\n');
    writer.write_all(&line).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_to_start_while_another_instance_holds_the_lock_before_binding() {
        let home_dir = tempfile::tempdir().unwrap();
        let home = Home::new(home_dir.path());
        let _other_instance = InstanceLock::acquire(home.root()).unwrap();
        drop(std::os::unix::net::UnixListener::bind(home.socket()).unwrap());
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let _context = runtime.enter();

        let started = Daemon::start(&home);

        assert!(matches!(started, Err(StartError::AlreadyRunning { .. })));
        assert!(home.socket().exists());
    }
}
