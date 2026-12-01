use std::path::PathBuf;

use obelus_protocol::Home;

use crate::failure::Failure;

pub fn obelusd_socket() -> Result<PathBuf, Failure> {
    let home = Home::from_env().map_err(|error| Failure::Usage(error.to_string()))?;
    Ok(home.socket())
}
