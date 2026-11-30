use std::process::ExitCode;

use obelus_protocol::SessionId;
use serde::Serialize;

#[derive(Serialize)]
#[serde(untagged)]
pub enum Output {
    Filed(Filed),
}

impl Output {
    pub fn render(&self) -> String {
        serde_json::to_string(self).expect("CLI output types serialize to JSON infallibly")
    }

    pub fn exit_code(&self) -> ExitCode {
        match self {
            Self::Filed(_) => ExitCode::SUCCESS,
        }
    }
}

#[derive(Serialize)]
pub struct Filed {
    id: String,
}

impl From<SessionId> for Filed {
    fn from(id: SessionId) -> Self {
        Self {
            id: id.as_str().to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::session_id;

    use super::*;

    #[test]
    fn filed_renders_as_an_object_holding_only_the_id() {
        let id = session_id("ob-abc123");

        assert_eq!(
            Output::Filed(Filed::from(id)).render(),
            r#"{"id":"ob-abc123"}"#
        );
    }
}
