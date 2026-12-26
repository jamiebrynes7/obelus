use std::fmt;
use std::str::FromStr;

use crate::session::SessionId;

const SESSION_URL_PREFIX: &str = "obelus://session/";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionUrl(SessionId);

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("invalid session url {0:?}: expected {SESSION_URL_PREFIX} followed by a session id")]
pub struct InvalidSessionUrl(String);

impl From<SessionId> for SessionUrl {
    fn from(id: SessionId) -> Self {
        Self(id)
    }
}

impl SessionUrl {
    pub fn session(&self) -> &SessionId {
        &self.0
    }
}

impl fmt::Display for SessionUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{SESSION_URL_PREFIX}{}", self.0)
    }
}

impl FromStr for SessionUrl {
    type Err = InvalidSessionUrl;

    fn from_str(url: &str) -> Result<Self, Self::Err> {
        url.strip_prefix(SESSION_URL_PREFIX)
            .and_then(|id| SessionId::try_from(id.to_owned()).ok())
            .map(Self)
            .ok_or_else(|| InvalidSessionUrl(url.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(id: &str) -> SessionId {
        SessionId::try_from(id.to_owned()).unwrap()
    }

    #[test]
    fn a_session_url_names_its_session_under_the_obelus_scheme() {
        assert_eq!(
            SessionUrl::from(id("ob-abc123")).to_string(),
            "obelus://session/ob-abc123"
        );
    }

    #[test]
    fn a_session_url_reads_back_as_the_session_it_was_written_for() {
        let url = SessionUrl::from(id("ob-9z8y7x"));

        assert_eq!(url.to_string().parse(), Ok(url));
    }

    #[test]
    fn urls_that_do_not_name_one_session_are_refused() {
        for url in [
            "obelus://session/",
            "obelus://session/ob-ABC123",
            "obelus://session/ob-abc123/",
            "obelus://sessions/ob-abc123",
            "https://session/ob-abc123",
            "ob-abc123",
        ] {
            assert_eq!(
                url.parse::<SessionUrl>(),
                Err(InvalidSessionUrl(url.to_owned())),
                "{url}"
            );
        }
    }
}
