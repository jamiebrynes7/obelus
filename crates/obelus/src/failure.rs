use std::process::ExitCode;

use obelus::client::ClientError;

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
            ClientError::RequestTooLarge { .. } => Self::Usage(error.to_string()),
            other => Self::Daemon(other),
        }
    }
}

impl Failure {
    pub fn exit_code(&self) -> ExitCode {
        match self {
            Self::Usage(_) => ExitCode::from(1),
            Self::Daemon(_) => ExitCode::from(2),
        }
    }
}
