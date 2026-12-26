use std::io;
use std::path::PathBuf;

use obelus_client::ClientError;
use obelus_protocol::{ErrorCode, HomeError, InvalidDescription, RequestTooLarge};

use crate::filing::git::GitError;
use crate::filing::local_images::BadReferences;
use crate::output::Exit;

#[derive(Debug, thiserror::Error)]
pub(crate) enum Failure {
    #[error(transparent)]
    Local(#[from] LocalError),
    #[error(transparent)]
    Daemon(ClientError),
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum LocalError {
    #[error("failed to read {}: {source}", .path.display())]
    Unreadable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to read stdin: {0}")]
    UnreadableStdin(#[source] io::Error),
    #[error("{} is not valid UTF-8 and cannot be filed", .0.display())]
    NotUtf8(PathBuf),
    #[error("failed to resolve the working directory: {0}")]
    NoWorkingDirectory(#[source] io::Error),
    #[error("cannot file {}: {bad}", .file.display())]
    UnusableImages { file: PathBuf, bad: BadReferences },
    #[error("--description-file: failed to read {}: {source}", .path.display())]
    UnreadableDescription {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("--description-file: {} is blank", .path.display())]
    BlankDescription {
        path: PathBuf,
        #[source]
        source: InvalidDescription,
    },
    #[error("nothing to review")]
    NothingToReview,
    #[error(transparent)]
    Git(#[from] GitError),
    #[error(transparent)]
    NoHome(HomeError),
    #[error("{RequestTooLarge}: the request is {bytes} bytes")]
    TooLarge { bytes: usize },
    #[error("obelusd: {message}")]
    Refused { message: String },
}

impl From<ClientError> for Failure {
    fn from(error: ClientError) -> Self {
        match error {
            ClientError::RequestTooLarge { bytes } => Self::Local(LocalError::TooLarge { bytes }),
            ClientError::RequestRejected {
                code: ErrorCode::RequestTooLarge | ErrorCode::UnusableContent,
                message,
            } => Self::Local(LocalError::Refused { message }),
            ClientError::NoHome(error) => Self::Local(LocalError::NoHome(error)),
            ClientError::RequestRejected {
                code:
                    ErrorCode::UnknownSession
                    | ErrorCode::AlreadyDecided
                    | ErrorCode::MalformedRequest
                    | ErrorCode::Storage,
                ..
            }
            | ClientError::NotRunning { .. }
            | ClientError::CannotConnect { .. }
            | ClientError::VersionMismatch(_)
            | ClientError::HandshakeRejected { .. }
            | ClientError::Connection(_)
            | ClientError::TimedOut { .. }
            | ClientError::Disconnected
            | ClientError::UnencodableRequest(_)
            | ClientError::MalformedResponse(_)
            | ClientError::UnexpectedResponse(_) => Self::Daemon(error),
        }
    }
}

impl Failure {
    pub(crate) fn exit_code(&self) -> Exit {
        match self {
            Self::Local(_) => Exit::Local,
            Self::Daemon(_) => Exit::Daemon,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unlocatable_obelus_home_is_a_local_failure() {
        let failure = Failure::from(ClientError::NoHome(HomeError));

        assert_eq!(failure.exit_code(), Exit::Local);
    }

    #[test]
    fn an_oversized_request_caught_by_the_client_is_a_local_failure() {
        let failure = Failure::from(ClientError::RequestTooLarge { bytes: usize::MAX });

        assert_eq!(failure.exit_code(), Exit::Local);
    }

    #[test]
    fn an_oversized_request_rejected_by_the_daemon_is_a_local_failure() {
        let failure = Failure::from(ClientError::RequestRejected {
            code: ErrorCode::RequestTooLarge,
            message: "request exceeds the limit".to_owned(),
        });

        assert_eq!(failure.exit_code(), Exit::Local);
        assert_eq!(failure.to_string(), "obelusd: request exceeds the limit");
    }

    #[test]
    fn content_the_daemon_finds_unusable_is_a_local_failure() {
        let failure = Failure::from(ClientError::RequestRejected {
            code: ErrorCode::UnusableContent,
            message: "attachment \"a.png\" is not a usable image: unsupported format".to_owned(),
        });

        assert_eq!(failure.exit_code(), Exit::Local);
    }

    #[test]
    fn a_malformed_request_is_a_daemon_failure() {
        let failure = Failure::from(ClientError::RequestRejected {
            code: ErrorCode::MalformedRequest,
            message: "attachment \"a.png\" is already attached".to_owned(),
        });

        assert_eq!(failure.exit_code(), Exit::Daemon);
    }

    #[test]
    fn any_other_daemon_rejection_is_a_daemon_failure() {
        let failure = Failure::from(ClientError::RequestRejected {
            code: ErrorCode::Storage,
            message: "disk full".to_owned(),
        });

        assert_eq!(failure.exit_code(), Exit::Daemon);
    }

    #[test]
    fn an_oversized_hello_rejected_by_the_daemon_is_a_daemon_failure() {
        let failure = Failure::from(ClientError::HandshakeRejected {
            code: ErrorCode::RequestTooLarge,
            message: "hello exceeds the limit".to_owned(),
        });

        assert_eq!(failure.exit_code(), Exit::Daemon);
    }
}
