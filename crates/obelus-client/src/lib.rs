use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use obelus_protocol::{
    ClientHello, DaemonHello, Event, MAX_REQUEST_BYTES, NewSession, PROTOCOL_VERSION, Request,
    Response, Session, SessionId, SessionSummary, VersionMismatch,
};
use serde::de::DeserializeOwned;

const REPLY_TIMEOUT: Duration = Duration::from_secs(30);

pub struct Client {
    reader: BufReader<UnixStream>,
    writer: UnixStream,
}

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error("obelusd is not running (socket {}): {source}", socket.display())]
    Unreachable {
        socket: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{0}")]
    VersionMismatch(#[source] VersionMismatch),
    #[error("obelusd: {message}")]
    Rejected { message: String },
    #[error("lost connection to obelusd: {0}")]
    Connection(#[source] io::Error),
    #[error("obelusd did not reply within {} seconds", REPLY_TIMEOUT.as_secs())]
    TimedOut,
    #[error("obelusd closed the connection")]
    Disconnected,
    #[error(
        "request of {bytes} bytes exceeds the {limit} byte limit",
        limit = MAX_REQUEST_BYTES
    )]
    RequestTooLarge { bytes: usize },
    #[error("failed to encode request: {0}")]
    UnencodableRequest(#[source] serde_json::Error),
    #[error("malformed response from obelusd: {0}")]
    MalformedResponse(#[source] serde_json::Error),
    #[error("unexpected response from obelusd: {0:?}")]
    UnexpectedResponse(Box<Response>),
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

    pub fn subscribe(mut self) -> Result<(Vec<SessionSummary>, Events), ClientError> {
        match self.request(&Request::Subscribe)? {
            Response::Subscribed { sessions } => {
                self.writer
                    .set_read_timeout(None)
                    .map_err(ClientError::Connection)?;
                Ok((sessions, Events { client: self }))
            }
            other => Err(unexpected(other)),
        }
    }

    fn request(&mut self, request: &Request) -> Result<Response, ClientError> {
        self.send(request)?;
        self.receive()
    }

    fn send(&mut self, message: &impl serde::Serialize) -> Result<(), ClientError> {
        let mut line = serde_json::to_vec(message).map_err(ClientError::UnencodableRequest)?;
        if line.len() > MAX_REQUEST_BYTES {
            return Err(ClientError::RequestTooLarge { bytes: line.len() });
        }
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

pub struct Events {
    client: Client,
}

impl Events {
    pub fn receive(&mut self) -> Result<Event, ClientError> {
        self.client.receive_line()
    }
}

fn unexpected(response: Response) -> ClientError {
    ClientError::UnexpectedResponse(Box::new(response))
}
