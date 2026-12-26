pub(crate) mod arguments;
pub(crate) mod git;
pub(crate) mod local_images;

use std::env;
use std::path::PathBuf;

use obelus_client::Client;
use obelus_protocol::NewSession;

use crate::failure::{Failure, LocalError};
use crate::filing::arguments::require_utf8;
use crate::filing::git::resolve_group;
use crate::filing::local_images::LocalImage;
use crate::output::Filed;

pub(crate) fn submit(session: NewSession, images: Vec<LocalImage>) -> Result<Filed, Failure> {
    let mut client = Client::connect()?;
    let id = client.create(session)?;
    if images.is_empty() {
        return Ok(Filed::from(id));
    }
    for image in images {
        client.attach(id.clone(), image.name, image.data)?;
    }
    client.commit(id.clone())?;
    Ok(Filed::from(id))
}

pub(crate) fn caller_group() -> Result<PathBuf, LocalError> {
    let working_dir = env::current_dir().map_err(LocalError::NoWorkingDirectory)?;
    require_utf8(resolve_group(&working_dir))
}
