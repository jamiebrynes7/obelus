use std::env;
use std::path::PathBuf;

use obelus_client::Client;
use obelus_protocol::{Home, NewSession};

use crate::commands::arguments::require_utf8;
use crate::failure::Failure;
use crate::git::resolve_group;
use crate::output::Filed;

pub fn submit(session: NewSession) -> Result<Filed, Failure> {
    let home = Home::from_env().map_err(|error| Failure::Usage(error.to_string()))?;
    let mut client = Client::connect(&home.socket())?;
    Ok(Filed::from(client.create(session)?))
}

pub fn caller_group() -> Result<PathBuf, Failure> {
    let working_dir = env::current_dir().map_err(|error| {
        Failure::Usage(format!("failed to resolve the working directory: {error}"))
    })?;
    require_utf8(resolve_group(&working_dir))
}
