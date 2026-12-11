use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const HOME_OVERRIDE_VAR: &str = "OBELUS_HOME";
const SOCKET_FILE_NAME: &str = "obelusd.sock";
const CONFIG_FILE_NAME: &str = "config.json";
const PREFERENCES_FILE_NAME: &str = "preferences.json";
const OVERRIDE_LOGS_DIR_NAME: &str = "logs";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home {
    root: PathBuf,
    logs: PathBuf,
}

#[derive(Debug, thiserror::Error)]
#[error(
    "cannot locate the obelus home: neither {} nor HOME is set",
    HOME_OVERRIDE_VAR
)]
pub struct HomeError;

pub fn user_home() -> Option<PathBuf> {
    set(env::var_os("HOME")).map(PathBuf::from)
}

fn set(variable: Option<OsString>) -> Option<OsString> {
    variable.filter(|value| !value.is_empty())
}

impl Home {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let logs = root.join(OVERRIDE_LOGS_DIR_NAME);
        Self { root, logs }
    }

    pub fn from_env() -> Result<Self, HomeError> {
        Self::resolve(env::var_os(HOME_OVERRIDE_VAR), env::var_os("HOME"))
    }

    fn resolve(
        override_root: Option<OsString>,
        user_home: Option<OsString>,
    ) -> Result<Self, HomeError> {
        if let Some(root) = set(override_root) {
            return Ok(Self::new(root));
        }
        let user_home = PathBuf::from(set(user_home).ok_or(HomeError)?);
        Ok(Self {
            root: user_home.join("Library/Application Support/obelus"),
            logs: user_home.join("Library/Logs/obelus"),
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn logs(&self) -> &Path {
        &self.logs
    }

    pub fn socket(&self) -> PathBuf {
        self.root.join(SOCKET_FILE_NAME)
    }

    pub fn config_file(&self) -> PathBuf {
        self.root.join(CONFIG_FILE_NAME)
    }

    pub fn preferences_file(&self) -> PathBuf {
        self.root.join(PREFERENCES_FILE_NAME)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_user_home_places_the_root_in_application_support_and_logs_in_library_logs() {
        let home = Home::resolve(None, Some("/Users/someone".into())).unwrap();

        assert_eq!(
            home.root(),
            Path::new("/Users/someone/Library/Application Support/obelus")
        );
        assert_eq!(home.logs(), Path::new("/Users/someone/Library/Logs/obelus"));
    }

    #[test]
    fn a_home_built_from_a_root_keeps_its_logs_inside_that_root() {
        let home = Home::new("/tmp/second");

        assert_eq!(home.logs(), Path::new("/tmp/second/logs"));
    }

    #[test]
    fn an_override_keeps_the_logs_inside_its_own_root() {
        let home =
            Home::resolve(Some("/tmp/second".into()), Some("/Users/someone".into())).unwrap();

        assert_eq!(home.root(), Path::new("/tmp/second"));
        assert_eq!(home.logs(), Path::new("/tmp/second/logs"));
    }

    #[test]
    fn empty_variables_count_as_unset() {
        let home = Home::resolve(Some("".into()), Some("/Users/someone".into())).unwrap();
        assert_eq!(home.logs(), Path::new("/Users/someone/Library/Logs/obelus"));

        assert!(Home::resolve(Some("".into()), Some("".into())).is_err());
    }
}
