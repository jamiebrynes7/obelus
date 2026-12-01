use std::env;
use std::path::PathBuf;

use obelus_client::Client;
use obelus_protocol::NewSession;

use crate::commands::arguments::require_utf8;
use crate::commands::socket::obelusd_socket;
use crate::failure::Failure;
use crate::git::resolve_group;
use crate::output::Filed;

pub fn submit(session: NewSession) -> Result<Filed, Failure> {
    let mut client = Client::connect(&obelusd_socket()?)?;
    Ok(Filed::from(client.create(session)?))
}

pub fn caller_group() -> Result<PathBuf, Failure> {
    let working_dir = env::current_dir().map_err(|error| {
        Failure::Usage(format!("failed to resolve the working directory: {error}"))
    })?;
    require_utf8(resolve_group(&working_dir))
}
