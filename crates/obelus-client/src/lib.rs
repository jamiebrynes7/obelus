use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use obelus_protocol::{
    AttachmentData, AttachmentKind, ClientHello, DaemonHello, Decision, ErrorCode, Event, Home,
    HomeError, MAX_REQUEST_BYTES, NewSession, PROTOCOL_VERSION, Request, Response, Ruling, Session,
    SessionId, SessionSummary, VersionMismatch,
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
    #[error(transparent)]
    NoHome(#[from] HomeError),
    #[error("{}", describe_unreachable(.socket, .source))]
    Unreachable {
        socket: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{0}")]
    VersionMismatch(#[source] VersionMismatch),
    #[error("obelusd rejected the handshake: {message}")]
    HandshakeRejected { code: ErrorCode, message: String },
    #[error("obelusd: {message}")]
    RequestRejected { code: ErrorCode, message: String },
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

impl ClientError {
    pub fn is_not_running(&self) -> bool {
        let Self::Unreachable { source, .. } = self else {
            return false;
        };
        means_not_listening(source)
    }

    pub fn means_daemon_gone(&self) -> bool {
        match self {
            Self::Unreachable { .. } | Self::Connection(_) | Self::Disconnected => true,
            Self::NoHome(_)
            | Self::VersionMismatch(_)
            | Self::HandshakeRejected { .. }
            | Self::RequestRejected { .. }
            | Self::TimedOut { .. }
            | Self::RequestTooLarge { .. }
            | Self::UnencodableRequest(_)
            | Self::MalformedResponse(_)
            | Self::UnexpectedResponse(_) => false,
        }
    }
}

fn means_not_listening(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
    )
}

fn describe_unreachable(socket: &Path, source: &io::Error) -> String {
    let socket = socket.display();
    if means_not_listening(source) {
        format!("obelusd is not running (socket {socket}): {source}")
    } else {
        format!(
            "cannot connect to obelusd (socket {socket}): {source}; \
             a sandbox may be denying access to the socket"
        )
    }
}

pub struct ConnectOptions {
    socket: Option<PathBuf>,
    default_reply_timeout: Duration,
}

impl Default for ConnectOptions {
    fn default() -> Self {
        Self {
            socket: None,
            default_reply_timeout: DEFAULT_REPLY_TIMEOUT,
        }
    }
}

impl ConnectOptions {
    pub fn socket(mut self, socket: impl Into<PathBuf>) -> Self {
        self.socket = Some(socket.into());
        self
    }

    pub fn default_reply_timeout(mut self, default_reply_timeout: Duration) -> Self {
        self.default_reply_timeout = default_reply_timeout;
        self
    }
}

impl Client {
    pub fn connect() -> Result<Self, ClientError> {
        Self::connect_with_options(ConnectOptions::default())
    }

    pub fn connect_with_options(options: ConnectOptions) -> Result<Self, ClientError> {
        let socket = match options.socket {
            Some(socket) => socket,
            None => Home::from_env()?.socket(),
        };
        let stream = UnixStream::connect(&socket)
            .map_err(|source| ClientError::Unreachable { socket, source })?;
        Self::handshake(stream, options.default_reply_timeout)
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
            DaemonHello::Error { code, message } => {
                Err(ClientError::HandshakeRejected { code, message })
            }
        }
    }

    pub fn create(&mut self, new_session: NewSession) -> Result<SessionId, ClientError> {
        match self.request(&Request::Create(new_session))? {
            Response::Created { id } => Ok(id),
            other => Err(unexpected(other)),
        }
    }

    pub fn attach(
        &mut self,
        id: SessionId,
        name: String,
        data: AttachmentData,
    ) -> Result<(), ClientError> {
        match self.request(&Request::Attach { id, name, data })? {
            Response::Attached => Ok(()),
            other => Err(unexpected(other)),
        }
    }

    pub fn commit(&mut self, id: SessionId) -> Result<(), ClientError> {
        match self.request(&Request::Commit { id })? {
            Response::Committed => Ok(()),
            other => Err(unexpected(other)),
        }
    }

    pub fn attachment(
        &mut self,
        id: SessionId,
        name: String,
    ) -> Result<(AttachmentKind, AttachmentData), ClientError> {
        match self.request(&Request::Attachment { id, name })? {
            Response::Attachment { kind, data } => Ok((kind, data)),
            other => Err(unexpected(other)),
        }
    }

    pub fn get(&mut self, id: SessionId) -> Result<Session, ClientError> {
        match self.request(&Request::Get { id })? {
            Response::Session { session } => Ok(*session),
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

    pub fn mark(&mut self, id: SessionId, read: bool) -> Result<(), ClientError> {
        match self.request(&Request::Mark { id, read })? {
            Response::Marked => Ok(()),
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
        match self.exchange(request, self.default_timeout())? {
            Response::Error { code, message } => {
                Err(ClientError::RequestRejected { code, message })
            }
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
    use std::thread;
    use std::time::{Duration, Instant};

    use obelus_protocol::{DaemonHello, ErrorCode, Response};
    use obelusd::test_support::{ScriptedConnection, ScriptedDaemon};

    use super::{Client, ClientError, ConnectOptions};

    const EPERM: i32 = 1;
    const SHORT_DEFAULT: Duration = Duration::from_millis(50);
    const SLOW_REPLY_DELAY: Duration = Duration::from_millis(500);

    fn unreachable(source: std::io::Error) -> ClientError {
        ClientError::Unreachable {
            socket: "/tmp/obelusd.sock".into(),
            source,
        }
    }

    #[test]
    fn an_absent_or_refusing_socket_means_obelusd_is_not_running() {
        for kind in [
            std::io::ErrorKind::NotFound,
            std::io::ErrorKind::ConnectionRefused,
        ] {
            let error = unreachable(kind.into());

            assert!(error.is_not_running(), "{kind:?}");
            let message = error.to_string();
            assert!(
                message.starts_with("obelusd is not running (socket /tmp/obelusd.sock): "),
                "{message}"
            );
            assert!(!message.contains("sandbox"), "{message}");
        }
    }

    #[test]
    fn a_denied_connect_names_the_error_and_suggests_a_sandbox() {
        let denied = || std::io::Error::from_raw_os_error(EPERM);
        let error = unreachable(denied());

        assert!(!error.is_not_running());
        let message = error.to_string();
        assert!(
            message.starts_with("cannot connect to obelusd (socket /tmp/obelusd.sock): "),
            "{message}"
        );
        assert!(message.contains(&denied().to_string()), "{message}");
        assert!(message.contains("sandbox"), "{message}");
        assert!(!message.contains("not running"), "{message}");
    }

    #[test]
    fn a_failure_after_connecting_does_not_mean_obelusd_is_not_running() {
        assert!(!ClientError::Disconnected.is_not_running());
        assert!(
            !ClientError::TimedOut {
                after: SHORT_DEFAULT
            }
            .is_not_running()
        );
    }

    #[test]
    fn a_daemon_that_cannot_be_reached_or_dropped_the_connection_is_gone() {
        let reset = || std::io::Error::from(std::io::ErrorKind::ConnectionReset);

        assert!(unreachable(std::io::Error::from_raw_os_error(EPERM)).means_daemon_gone());
        assert!(ClientError::Connection(reset()).means_daemon_gone());
        assert!(ClientError::Disconnected.means_daemon_gone());
    }

    #[test]
    fn a_daemon_that_answered_or_hung_is_not_gone() {
        let rejection = ClientError::RequestRejected {
            code: ErrorCode::UnknownSession,
            message: "unknown session".to_owned(),
        };

        assert!(!rejection.means_daemon_gone());
        assert!(
            !ClientError::TimedOut {
                after: SHORT_DEFAULT
            }
            .means_daemon_gone()
        );
    }

    fn connect_to(
        daemon: &ScriptedDaemon,
        default_reply_timeout: Duration,
    ) -> Result<Client, ClientError> {
        Client::connect_with_options(
            ConnectOptions::default()
                .socket(daemon.home().socket())
                .default_reply_timeout(default_reply_timeout),
        )
    }

    fn client_of(daemon: &ScriptedDaemon, default_reply_timeout: Duration) -> Client {
        connect_to(daemon, default_reply_timeout).unwrap()
    }

    fn daemon_answering_one_request(
        answer: impl Fn(&mut ScriptedConnection) + Send + Sync + 'static,
    ) -> ScriptedDaemon {
        ScriptedDaemon::serve(move |mut connection| {
            connection.greet();
            connection.next_request();
            answer(&mut connection);
        })
    }

    #[test]
    fn a_rejected_hello_is_a_handshake_rejection() {
        let daemon = ScriptedDaemon::serve(|mut connection| {
            connection.answer_hello(&DaemonHello::Error {
                code: ErrorCode::RequestTooLarge,
                message: "hello exceeds the limit".to_owned(),
            });
        });

        let outcome = connect_to(&daemon, SHORT_DEFAULT);

        assert!(
            matches!(
                &outcome,
                Err(ClientError::HandshakeRejected { code: ErrorCode::RequestTooLarge, message })
                    if message == "hello exceeds the limit"
            ),
            "{:?}",
            outcome.err()
        );
        daemon.finish();
    }

    #[test]
    fn an_ordinary_request_times_out_after_the_default() {
        let daemon = daemon_answering_one_request(|connection| {
            connection.wait_for_the_client_to_leave();
        });
        let mut client = client_of(&daemon, SHORT_DEFAULT);

        let outcome = client.list();

        assert!(matches!(
            outcome,
            Err(ClientError::TimedOut { after }) if after == SHORT_DEFAULT
        ));
        drop(client);
        daemon.finish();
    }

    #[test]
    fn a_client_whose_default_outlasts_a_slow_reply_receives_it() {
        let daemon = daemon_answering_one_request(|connection| {
            thread::sleep(SLOW_REPLY_DELAY);
            connection.reply(&Response::Sessions { sessions: vec![] });
        });
        let mut client = client_of(&daemon, SLOW_REPLY_DELAY * 10);

        let sessions = client.list();

        assert!(matches!(sessions, Ok(sessions) if sessions.is_empty()));
        daemon.finish();
    }

    #[test]
    fn an_error_response_is_rejected_with_its_code() {
        let daemon = daemon_answering_one_request(|connection| {
            connection.reply(&Response::Error {
                code: ErrorCode::Storage,
                message: "failed to store session: disk full".to_owned(),
            });
        });
        let mut client = client_of(&daemon, SHORT_DEFAULT);

        let outcome = client.list();

        assert!(
            matches!(
                &outcome,
                Err(ClientError::RequestRejected { code: ErrorCode::Storage, message })
                    if message == "failed to store session: disk full"
            ),
            "{outcome:?}"
        );
        daemon.finish();
    }

    #[test]
    fn an_event_stream_stays_open_past_the_default_timeout() {
        let daemon = daemon_answering_one_request(|connection| {
            connection.reply(&Response::Subscribed { sessions: vec![] });
            thread::sleep(SLOW_REPLY_DELAY);
        });
        let client = client_of(&daemon, SHORT_DEFAULT);

        let (_, mut events) = client.subscribe().unwrap();
        let waiting_since = Instant::now();

        assert!(matches!(events.receive(), Err(ClientError::Disconnected)));
        assert!(waiting_since.elapsed() > SHORT_DEFAULT);
        daemon.finish();
    }
}
