use std::process::ExitCode;

use obelus::client::ClientError;

#[derive(Debug, thiserror::Error)]
pub enum Failure {
    #[error("{0}")]
    Usage(String),
    #[error(transparent)]
    Daemon(#[from] ClientError),
}

impl Failure {
    pub fn exit_code(&self) -> ExitCode {
        match self {
            Self::Usage(_) => ExitCode::from(1),
            Self::Daemon(_) => ExitCode::from(2),
        }
    }
}
