use std::env;
use std::path::PathBuf;

use obelus_client::{Client, ClientError};
use obelus_protocol::{ErrorCode, NewSession};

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
        let name = image.name;
        client
            .attach(id.clone(), name.clone(), image.data)
            .map_err(|error| refused_attachment(&name, error))?;
    }
    client.commit(id.clone())?;
    Ok(Filed::from(id))
}

fn refused_attachment(name: &str, error: ClientError) -> Failure {
    match error {
        ClientError::RequestRejected {
            code: ErrorCode::MalformedRequest,
            message,
        } => Failure::Usage(format!("obelusd refused image {name}: {message}")),
        other => Failure::from(other),
    }
}

pub fn caller_group() -> Result<PathBuf, Failure> {
    let working_dir = env::current_dir().map_err(|error| {
        Failure::Usage(format!("failed to resolve the working directory: {error}"))
    })?;
    require_utf8(resolve_group(&working_dir))
}
