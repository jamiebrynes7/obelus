use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use obelus_client::Client;
use obelus_protocol::{Filing, Home, NewSession, Subject, Title};

use crate::failure::Failure;
use crate::git::resolve_group;
use crate::output::Filed;

pub fn annotate(title: String, file: &Path) -> Result<Filed, Failure> {
    let title =
        Title::try_from(title).map_err(|error| Failure::Usage(format!("--title: {error}")))?;
    let unreadable = |error: std::io::Error| {
        Failure::Usage(format!("failed to read {}: {error}", file.display()))
    };
    let path = require_utf8(fs::canonicalize(file).map_err(unreadable)?)?;
    let snapshot = fs::read_to_string(&path).map_err(unreadable)?;
    let working_dir = env::current_dir().map_err(|error| {
        Failure::Usage(format!("failed to resolve the working directory: {error}"))
    })?;
    let group = require_utf8(resolve_group(&working_dir))?;
    let home = Home::from_env().map_err(|error| Failure::Usage(error.to_string()))?;

    let mut client = Client::connect(&home.socket())?;
    let id = client.create(NewSession {
        filing: Filing {
            title,
            group,
            subject: Subject::Annotate { path },
        },
        snapshot,
    })?;
    Ok(Filed::from(id))
}

fn require_utf8(path: PathBuf) -> Result<PathBuf, Failure> {
    if path.to_str().is_some() {
        Ok(path)
    } else {
        Err(Failure::Usage(format!(
            "{} is not valid UTF-8 and cannot be filed",
            path.display()
        )))
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    use super::*;

    #[test]
    fn a_non_utf8_path_is_a_usage_failure() {
        let path = PathBuf::from(OsStr::from_bytes(b"/tmp/\xff.md"));

        assert!(matches!(require_utf8(path), Err(Failure::Usage(_))));
    }

    #[test]
    fn a_utf8_path_passes_through() {
        let path = PathBuf::from("/tmp/doc.md");

        assert_eq!(require_utf8(path.clone()).unwrap(), path);
    }
}
