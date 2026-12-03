use std::fs;
use std::path::Path;

use obelus_protocol::{Filing, NewSession, Subject};

use crate::commands::arguments::{parse_title, require_utf8};
use crate::commands::submit::{caller_group, submit};
use crate::failure::Failure;
use crate::output::Filed;

pub fn annotate(title: String, file: &Path) -> Result<Filed, Failure> {
    let title = parse_title(title)?;
    let unreadable = |error: std::io::Error| {
        Failure::Usage(format!("failed to read {}: {error}", file.display()))
    };
    let path = require_utf8(fs::canonicalize(file).map_err(unreadable)?)?;
    let snapshot = fs::read_to_string(&path).map_err(unreadable)?;
    let group = caller_group()?;

    submit(NewSession {
        filing: Filing {
            title,
            group,
            subject: Subject::Annotate { path },
        },
        snapshot,
        description: None,
    })
}
