use std::convert::Infallible;
use std::fmt;
use std::io;
use std::os::unix::net::UnixStream as StdUnixStream;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use obelus_protocol::{
    ClientHello, DaemonHello, Home, PROTOCOL_VERSION, Request, Response, VersionMismatch,
};
use serde::Serialize;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::unix::OwnedWriteHalf;
use tokio::net::{UnixListener, UnixStream};

use crate::store::Store;

const ACCEPT_RETRY_DELAY: Duration = Duration::from_millis(100);

pub struct Daemon {
    listener: UnixListener,
    store: Arc<Mutex<Store>>,
}

#[derive(Debug)]
pub enum StartError {
    OpenStore { root: PathBuf, source: io::Error },
    AlreadyRunning { socket: PathBuf },
    Bind { socket: PathBuf, source: io::Error },
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OpenStore { root, source } => {
                write!(
                    f,
                    "failed to open the store at {}: {source}",
                    root.display()
                )
            }
            Self::AlreadyRunning { socket } => {
                write!(f, "obelusd is already running on {}", socket.display())
            }
            Self::Bind { socket, source } => {
                write!(f, "failed to listen on {}: {source}", socket.display())
            }
        }
    }
}

impl std::error::Error for StartError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::OpenStore { source, .. } | Self::Bind { source, .. } => Some(source),
            Self::AlreadyRunning { .. } => None,
        }
    }
}

impl Daemon {
    pub fn start(home: &Home) -> Result<Self, StartError> {
        let store = Store::open(home.root()).map_err(|source| StartError::OpenStore {
            root: home.root().to_path_buf(),
            source,
        })?;
        let listener = bind_socket(home.socket())?;
        Ok(Self {
            listener,
            store: Arc::new(Mutex::new(store)),
        })
    }

    pub async fn serve(self) -> Infallible {
        loop {
            match self.listener.accept().await {
                Ok((stream, _)) => {
                    let store = Arc::clone(&self.store);
                    tokio::spawn(async move {
                        if let Err(error) = serve_connection(stream, store).await {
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

fn bind_socket(socket: PathBuf) -> Result<UnixListener, StartError> {
    if socket.exists() {
        if StdUnixStream::connect(&socket).is_ok() {
            return Err(StartError::AlreadyRunning { socket });
        }
        if let Err(source) = std::fs::remove_file(&socket) {
            return Err(StartError::Bind { socket, source });
        }
    }
    UnixListener::bind(&socket).map_err(|source| StartError::Bind { socket, source })
}

async fn serve_connection(stream: UnixStream, store: Arc<Mutex<Store>>) -> io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();

    let Some(hello) = lines.next_line().await? else {
        return Ok(());
    };
    let reply = match serde_json::from_str::<ClientHello>(&hello) {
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
    };
    let accepted = matches!(reply, DaemonHello::Hello { .. });
    send(&mut writer, &reply).await?;
    if !accepted {
        return Ok(());
    }

    while let Some(line) = lines.next_line().await? {
        let response = match serde_json::from_str::<Request>(&line) {
            Ok(request) => {
                let store = Arc::clone(&store);
                tokio::task::spawn_blocking(move || respond(request, &store))
                    .await
                    .map_err(io::Error::other)?
            }
            Err(error) => Response::Error {
                message: format!("malformed request: {error}"),
            },
        };
        send(&mut writer, &response).await?;
    }
    Ok(())
}

fn respond(request: Request, store: &Mutex<Store>) -> Response {
    let mut store = store.lock().expect("store lock poisoned");
    match request {
        Request::Create(new_session) => match store.create(new_session, Timestamp::now()) {
            Ok(metadata) => Response::Created { id: metadata.id },
            Err(error) => storage_failure("failed to store session", &error),
        },
        Request::Get { id } => match store.get(&id) {
            Ok(Some(session)) => Response::Session { session },
            Ok(None) => Response::Error {
                message: format!("unknown session {id}"),
            },
            Err(error) => storage_failure(&format!("failed to read session {id}"), &error),
        },
        Request::List => Response::Sessions {
            sessions: store.list(),
        },
    }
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
