use obelus_client::ClientError;
use obelus_protocol::ErrorCode;

use crate::exit::Exit;

#[derive(Debug, thiserror::Error)]
pub enum Failure {
    #[error("{0}")]
    Usage(String),
    #[error(transparent)]
    Daemon(ClientError),
}

impl From<ClientError> for Failure {
    fn from(error: ClientError) -> Self {
        match error {
            ClientError::RequestTooLarge { .. }
            | ClientError::RequestRejected {
                code: ErrorCode::RequestTooLarge | ErrorCode::UnusableContent,
                ..
            }
            | ClientError::NoHome(_) => Self::Usage(error.to_string()),
            ClientError::RequestRejected {
                code:
                    ErrorCode::UnknownSession
                    | ErrorCode::AlreadyDecided
                    | ErrorCode::MalformedRequest
                    | ErrorCode::Storage,
                ..
            }
            | ClientError::Unreachable { .. }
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
    pub fn exit_code(&self) -> Exit {
        match self {
            Self::Usage(_) => Exit::Usage,
            Self::Daemon(_) => Exit::Daemon,
        }
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::HomeError;

    use super::*;

    #[test]
    fn an_unlocatable_obelus_home_is_a_usage_failure() {
        let failure = Failure::from(ClientError::NoHome(HomeError));

        assert_eq!(failure.exit_code(), Exit::Usage);
    }

    #[test]
    fn an_oversized_request_caught_by_the_client_is_a_usage_failure() {
        let failure = Failure::from(ClientError::RequestTooLarge { bytes: usize::MAX });

        assert_eq!(failure.exit_code(), Exit::Usage);
    }

    #[test]
    fn an_oversized_request_rejected_by_the_daemon_is_a_usage_failure() {
        let failure = Failure::from(ClientError::RequestRejected {
            code: ErrorCode::RequestTooLarge,
            message: "request exceeds the limit".to_owned(),
        });

        assert_eq!(failure.exit_code(), Exit::Usage);
        assert_eq!(failure.to_string(), "obelusd: request exceeds the limit");
    }

    #[test]
    fn content_the_daemon_finds_unusable_is_a_usage_failure() {
        let failure = Failure::from(ClientError::RequestRejected {
            code: ErrorCode::UnusableContent,
            message: "attachment \"a.png\" is not a usable image: unsupported format".to_owned(),
        });

        assert_eq!(failure.exit_code(), Exit::Usage);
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
