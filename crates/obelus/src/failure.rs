use obelus_client::ClientError;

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
            ClientError::RequestTooLarge { .. } => Self::Usage(error.to_string()),
            other => Self::Daemon(other),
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
