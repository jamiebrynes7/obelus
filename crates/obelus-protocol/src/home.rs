use std::env;
use std::path::{Path, PathBuf};

const HOME_OVERRIDE_VAR: &str = "OBELUS_HOME";
const SOCKET_FILE_NAME: &str = "obelusd.sock";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home(PathBuf);

#[derive(Debug, thiserror::Error)]
#[error(
    "cannot locate the obelus home: neither {} nor HOME is set",
    HOME_OVERRIDE_VAR
)]
pub struct HomeError;

impl Home {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self(root.into())
    }

    pub fn from_env() -> Result<Self, HomeError> {
        if let Some(root) = env::var_os(HOME_OVERRIDE_VAR).filter(|root| !root.is_empty()) {
            return Ok(Self::new(root));
        }
        let user_home = env::var_os("HOME")
            .filter(|home| !home.is_empty())
            .ok_or(HomeError)?;
        Ok(Self::new(
            PathBuf::from(user_home).join("Library/Application Support/obelus"),
        ))
    }

    pub fn root(&self) -> &Path {
        &self.0
    }

    pub fn socket(&self) -> PathBuf {
        self.0.join(SOCKET_FILE_NAME)
    }
}
