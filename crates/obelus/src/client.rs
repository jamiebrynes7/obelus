use std::fmt;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use obelus_protocol::{
    ClientHello, DaemonHello, NewSession, PROTOCOL_VERSION, Request, Response, Session, SessionId,
    SessionSummary, VersionMismatch,
};
use serde::de::DeserializeOwned;

const REPLY_TIMEOUT: Duration = Duration::from_secs(30);

pub struct Client {
    reader: BufReader<UnixStream>,
    writer: UnixStream,
}

#[derive(Debug)]
pub enum ClientError {
    Unreachable { socket: PathBuf, source: io::Error },
    VersionMismatch(VersionMismatch),
    Rejected { message: String },
    Connection(io::Error),
    TimedOut,
    Disconnected,
    UnencodableRequest(serde_json::Error),
    MalformedResponse(serde_json::Error),
    UnexpectedResponse(Box<Response>),
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreachable { socket, source } => write!(
                f,
                "obelusd is not running (socket {}): {source}",
                socket.display()
            ),
            Self::VersionMismatch(mismatch) => mismatch.fmt(f),
            Self::Rejected { message } => write!(f, "obelusd: {message}"),
            Self::Connection(source) => write!(f, "lost connection to obelusd: {source}"),
            Self::TimedOut => write!(
                f,
                "obelusd did not reply within {} seconds",
                REPLY_TIMEOUT.as_secs()
            ),
            Self::Disconnected => f.write_str("obelusd closed the connection"),
            Self::UnencodableRequest(source) => write!(f, "failed to encode request: {source}"),
            Self::MalformedResponse(source) => {
                write!(f, "malformed response from obelusd: {source}")
            }
            Self::UnexpectedResponse(response) => {
                write!(f, "unexpected response from obelusd: {response:?}")
            }
        }
    }
}

impl std::error::Error for ClientError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Unreachable { source, .. } | Self::Connection(source) => Some(source),
            Self::MalformedResponse(source) | Self::UnencodableRequest(source) => Some(source),
            Self::VersionMismatch(mismatch) => Some(mismatch),
            Self::Rejected { .. }
            | Self::TimedOut
            | Self::Disconnected
            | Self::UnexpectedResponse(_) => None,
        }
    }
}

impl Client {
    pub fn connect(socket: &Path) -> Result<Self, ClientError> {
        let writer = UnixStream::connect(socket).map_err(|source| ClientError::Unreachable {
            socket: socket.to_path_buf(),
            source,
        })?;
        writer
            .set_read_timeout(Some(REPLY_TIMEOUT))
            .map_err(ClientError::Connection)?;
        let reader = BufReader::new(writer.try_clone().map_err(ClientError::Connection)?);
        let mut client = Self { reader, writer };
        client.send(&ClientHello::Hello {
            version: PROTOCOL_VERSION,
        })?;
        match client.receive_line()? {
            DaemonHello::Hello { version } if version == PROTOCOL_VERSION => Ok(client),
            DaemonHello::Hello { version } => Err(ClientError::VersionMismatch(VersionMismatch {
                client: PROTOCOL_VERSION,
                daemon: version,
            })),
            DaemonHello::VersionMismatch(mismatch) => Err(ClientError::VersionMismatch(mismatch)),
            DaemonHello::Error { message } => Err(ClientError::Rejected { message }),
        }
    }

    pub fn create(&mut self, new_session: NewSession) -> Result<SessionId, ClientError> {
        match self.request(&Request::Create(new_session))? {
            Response::Created { id } => Ok(id),
            other => Err(unexpected(other)),
        }
    }

    pub fn get(&mut self, id: SessionId) -> Result<Session, ClientError> {
        match self.request(&Request::Get { id })? {
            Response::Session { session } => Ok(session),
            other => Err(unexpected(other)),
        }
    }

    pub fn list(&mut self) -> Result<Vec<SessionSummary>, ClientError> {
        match self.request(&Request::List)? {
            Response::Sessions { sessions } => Ok(sessions),
            other => Err(unexpected(other)),
        }
    }

    fn request(&mut self, request: &Request) -> Result<Response, ClientError> {
        self.send(request)?;
        self.receive()
    }

    fn send(&mut self, message: &impl serde::Serialize) -> Result<(), ClientError> {
        let mut line = serde_json::to_vec(message).map_err(ClientError::UnencodableRequest)?;
        line.push(b'\n');
        self.writer
            .write_all(&line)
            .map_err(ClientError::Connection)
    }

    fn receive(&mut self) -> Result<Response, ClientError> {
        match self.receive_line()? {
            Response::Error { message } => Err(ClientError::Rejected { message }),
            response => Ok(response),
        }
    }

    fn receive_line<T: DeserializeOwned>(&mut self) -> Result<T, ClientError> {
        let mut line = String::new();
        let read = self.reader.read_line(&mut line).map_err(|error| {
            if matches!(
                error.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
            ) {
                ClientError::TimedOut
            } else {
                ClientError::Connection(error)
            }
        })?;
        if read == 0 {
            return Err(ClientError::Disconnected);
        }
        serde_json::from_str(&line).map_err(ClientError::MalformedResponse)
    }
}

fn unexpected(response: Response) -> ClientError {
    ClientError::UnexpectedResponse(Box::new(response))
}
