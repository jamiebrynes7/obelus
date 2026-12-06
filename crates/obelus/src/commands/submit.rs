use std::env;
use std::path::PathBuf;

use obelus_client::Client;
use obelus_protocol::NewSession;

use crate::commands::arguments::require_utf8;
use crate::failure::Failure;
use crate::git::resolve_group;
use crate::local_images::LocalImage;
use crate::output::Filed;

pub fn submit(session: NewSession, images: Vec<LocalImage>) -> Result<Filed, Failure> {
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

pub fn caller_group() -> Result<PathBuf, Failure> {
    let working_dir = env::current_dir().map_err(|error| {
        Failure::Usage(format!("failed to resolve the working directory: {error}"))
    })?;
    require_utf8(resolve_group(&working_dir))
}
