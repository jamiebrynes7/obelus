use std::fs;
use std::path::Path;

use obelus_protocol::{Filing, NewSession, Subject, Title, local_image_references};

use crate::commands::arguments::require_utf8;
use crate::commands::submit::{caller_group, submit};
use crate::failure::{Failure, LocalError};
use crate::local_images::{BadReferences, LocalImage};
use crate::output::Filed;

pub(crate) fn annotate(title: Title, file: &Path) -> Result<Filed, Failure> {
    let unreadable = |source| LocalError::Unreadable {
        path: file.to_path_buf(),
        source,
    };
    let path = require_utf8(fs::canonicalize(file).map_err(unreadable)?)?;
    let snapshot = fs::read_to_string(&path).map_err(unreadable)?;
    let doc_dir = path
        .parent()
        .expect("a canonical path to a file has a parent directory");
    let mut images = Vec::new();
    let mut bad = Vec::new();
    for reference in local_image_references(&snapshot) {
        match LocalImage::read(doc_dir, reference) {
            Ok(image) => images.push(image),
            Err(reference) => bad.push(reference),
        }
    }
    if let Some(bad) = BadReferences::new(bad) {
        return Err(LocalError::UnusableImages {
            file: file.to_path_buf(),
            bad,
        }
        .into());
    }
    let group = caller_group()?;

    submit(
        NewSession {
            filing: Filing {
                title,
                group,
                subject: Subject::Annotate { path },
            },
            snapshot,
            description: None,
            attachments: images.iter().map(LocalImage::declaration).collect(),
        },
        images,
    )
}
