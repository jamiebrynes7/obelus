use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use obelus_protocol::{
    ClientHello, DaemonHello, Decision, ErrorCode, Event, MAX_REQUEST_BYTES, NewSession,
    PROTOCOL_VERSION, Request, Response, Ruling, Session, SessionId, SessionSummary,
    VersionMismatch,
};
use serde::de::DeserializeOwned;

const DEFAULT_REPLY_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReplyTimeout {
    After(Duration),
    Never,
}

pub struct Client {
    reader: BufReader<UnixStream>,
    writer: UnixStream,
    default_reply_timeout: Duration,
    reply_timeout: ReplyTimeout,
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
    Rejected { code: ErrorCode, message: String },
    #[error("lost connection to obelusd: {0}")]
    Connection(#[source] io::Error),
    #[error("obelusd did not reply within {after:?}")]
    TimedOut { after: Duration },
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
        let stream = UnixStream::connect(socket).map_err(|source| ClientError::Unreachable {
            socket: socket.to_path_buf(),
            source,
        })?;
        Self::handshake(stream, DEFAULT_REPLY_TIMEOUT)
    }

    fn handshake(stream: UnixStream, default_reply_timeout: Duration) -> Result<Self, ClientError> {
        let reader = BufReader::new(stream.try_clone().map_err(ClientError::Connection)?);
        let mut client = Self {
            reader,
            writer: stream,
            default_reply_timeout,
            reply_timeout: ReplyTimeout::Never,
        };
        let hello = ClientHello::Hello {
            version: PROTOCOL_VERSION,
        };
        match client.exchange(&hello, client.default_timeout())? {
            DaemonHello::Hello { version } if version == PROTOCOL_VERSION => Ok(client),
            DaemonHello::Hello { version } => Err(ClientError::VersionMismatch(VersionMismatch {
                client: PROTOCOL_VERSION,
                daemon: version,
            })),
            DaemonHello::VersionMismatch(mismatch) => Err(ClientError::VersionMismatch(mismatch)),
            DaemonHello::Error { code, message } => Err(ClientError::Rejected { code, message }),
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

    pub fn decide(&mut self, id: SessionId, ruling: Ruling) -> Result<Decision, ClientError> {
        match self.request(&Request::Decide { id, ruling })? {
            Response::Decided { decision } => Ok(decision),
            other => Err(unexpected(other)),
        }
    }

    pub fn decision(&mut self, id: SessionId) -> Result<Option<Decision>, ClientError> {
        match self.request(&Request::Decision { id })? {
            Response::Decided { decision } => Ok(Some(decision)),
            Response::Pending => Ok(None),
            other => Err(unexpected(other)),
        }
    }

    pub fn subscribe(mut self) -> Result<(Vec<SessionSummary>, Events), ClientError> {
        match self.request(&Request::Subscribe)? {
            Response::Subscribed { sessions } => {
                self.apply_read_timeout(ReplyTimeout::Never)?;
                Ok((sessions, Events { client: self }))
            }
            other => Err(unexpected(other)),
        }
    }

    fn request(&mut self, request: &Request) -> Result<Response, ClientError> {
        self.request_within(request, self.default_timeout())
    }

    fn request_within(
        &mut self,
        request: &Request,
        timeout: ReplyTimeout,
    ) -> Result<Response, ClientError> {
        match self.exchange(request, timeout)? {
            Response::Error { code, message } => Err(ClientError::Rejected { code, message }),
            response => Ok(response),
        }
    }

    fn exchange<T: DeserializeOwned>(
        &mut self,
        message: &impl serde::Serialize,
        timeout: ReplyTimeout,
    ) -> Result<T, ClientError> {
        self.apply_read_timeout(timeout)?;
        self.send(message)?;
        self.receive_line()
    }

    fn apply_read_timeout(&mut self, timeout: ReplyTimeout) -> Result<(), ClientError> {
        let read_timeout = match timeout {
            ReplyTimeout::After(after) => Some(after),
            ReplyTimeout::Never => None,
        };
        self.writer
            .set_read_timeout(read_timeout)
            .map_err(ClientError::Connection)?;
        self.reply_timeout = timeout;
        Ok(())
    }

    fn default_timeout(&self) -> ReplyTimeout {
        ReplyTimeout::After(self.default_reply_timeout)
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

    fn receive_line<T: DeserializeOwned>(&mut self) -> Result<T, ClientError> {
        let timeout = self.reply_timeout;
        let mut line = String::new();
        let read = self.reader.read_line(&mut line).map_err(|error| {
            if let (
                ReplyTimeout::After(after),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut,
            ) = (timeout, error.kind())
            {
                ClientError::TimedOut { after }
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

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::thread::{self, JoinHandle};
    use std::time::Duration;

    use obelus_protocol::{DaemonHello, ErrorCode, PROTOCOL_VERSION, Request, Response};

    use super::{Client, ClientError, ReplyTimeout};

    const SHORT_DEFAULT: Duration = Duration::from_millis(50);
    const SLOW_REPLY_DELAY: Duration = Duration::from_millis(500);

    fn fake_daemon(
        stream: UnixStream,
        answer: impl FnOnce(&mut UnixStream) + Send + 'static,
    ) -> JoinHandle<()> {
        thread::spawn(move || {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut writer = stream;
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            writeln!(
                writer,
                "{}",
                serde_json::to_string(&DaemonHello::Hello {
                    version: PROTOCOL_VERSION
                })
                .unwrap()
            )
            .unwrap();
            line.clear();
            reader.read_line(&mut line).unwrap();
            answer(&mut writer);
        })
    }

    fn reply(writer: &mut UnixStream, response: &Response) {
        let _ = writeln!(writer, "{}", serde_json::to_string(response).unwrap());
    }

    fn client_of_slow_daemon() -> (Client, JoinHandle<()>) {
        client_of_daemon_answering(|writer| {
            thread::sleep(SLOW_REPLY_DELAY);
            reply(writer, &Response::Sessions { sessions: vec![] });
        })
    }

    fn client_of_daemon_answering(
        answer: impl FnOnce(&mut UnixStream) + Send + 'static,
    ) -> (Client, JoinHandle<()>) {
        let (client_end, daemon_end) = UnixStream::pair().unwrap();
        let daemon = fake_daemon(daemon_end, answer);
        (
            Client::handshake(client_end, SHORT_DEFAULT).unwrap(),
            daemon,
        )
    }

    #[test]
    fn an_ordinary_request_times_out_after_the_default() {
        let (mut client, daemon) = client_of_slow_daemon();

        let outcome = client.list();

        assert!(matches!(
            outcome,
            Err(ClientError::TimedOut { after }) if after == SHORT_DEFAULT
        ));
        drop(client);
        daemon.join().unwrap();
    }

    #[test]
    fn a_request_that_opts_out_of_the_timeout_receives_a_slow_reply() {
        let (mut client, daemon) = client_of_slow_daemon();

        let reply = client.request_within(&Request::List, ReplyTimeout::Never);

        assert!(matches!(reply, Ok(Response::Sessions { sessions }) if sessions.is_empty()));
        daemon.join().unwrap();
    }

    #[test]
    fn a_request_with_a_caller_chosen_timeout_longer_than_the_reply_receives_it() {
        let (mut client, daemon) = client_of_slow_daemon();

        let reply =
            client.request_within(&Request::List, ReplyTimeout::After(SLOW_REPLY_DELAY * 10));

        assert!(matches!(reply, Ok(Response::Sessions { sessions }) if sessions.is_empty()));
        daemon.join().unwrap();
    }

    #[test]
    fn an_error_response_is_rejected_with_its_code() {
        let (mut client, daemon) = client_of_daemon_answering(|writer| {
            reply(
                writer,
                &Response::Error {
                    code: ErrorCode::Storage,
                    message: "failed to store session: disk full".to_owned(),
                },
            );
        });

        let outcome = client.list();

        assert!(
            matches!(
                &outcome,
                Err(ClientError::Rejected { code: ErrorCode::Storage, message })
                    if message == "failed to store session: disk full"
            ),
            "{outcome:?}"
        );
        daemon.join().unwrap();
    }

    #[test]
    fn an_event_stream_stays_open_past_the_default_timeout() {
        let (client, daemon) = client_of_daemon_answering(|writer| {
            reply(writer, &Response::Subscribed { sessions: vec![] });
            thread::sleep(SLOW_REPLY_DELAY);
        });

        let (_, mut events) = client.subscribe().unwrap();

        assert!(matches!(events.receive(), Err(ClientError::Disconnected)));
        daemon.join().unwrap();
    }
}
