use std::fs;
use std::path::Path;

use obelus_protocol::{Filing, NewSession, Subject, local_image_references};

use crate::commands::arguments::{parse_title, require_utf8};
use crate::commands::submit::{caller_group, submit};
use crate::failure::Failure;
use crate::local_images::{BadReference, LocalImage, read_local_images};
use crate::output::Filed;

pub fn annotate(title: String, file: &Path) -> Result<Filed, Failure> {
    let title = parse_title(title)?;
    let unreadable = |error: std::io::Error| {
        Failure::Usage(format!("failed to read {}: {error}", file.display()))
    };
    let path = require_utf8(fs::canonicalize(file).map_err(unreadable)?)?;
    let snapshot = fs::read_to_string(&path).map_err(unreadable)?;
    let doc_dir = path
        .parent()
        .expect("a canonical path to a file has a parent directory");
    let images = read_local_images(doc_dir, local_image_references(&snapshot))
        .map_err(|bad| unusable_images(file, &bad))?;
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

fn unusable_images(file: &Path, bad: &[BadReference]) -> Failure {
    let listed: String = bad.iter().map(|bad| format!("\n  {bad}")).collect();
    Failure::Usage(format!(
        "cannot file {}: {} of its local images cannot be attached:{listed}",
        file.display(),
        bad.len()
    ))
}
