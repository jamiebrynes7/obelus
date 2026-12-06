use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use obelus_protocol::{Filing, NewSession, Subject};

use crate::commands::arguments::parse_title;
use crate::commands::submit::{caller_group, submit};
use crate::failure::Failure;
use crate::git::{DiffBase, working_tree_patch};
use crate::output::Filed;

pub enum PatchSource {
    WorkingTree { dir: PathBuf, base: DiffBase },
    File(PathBuf),
    Stdin,
}

pub fn review(
    title: String,
    source: PatchSource,
    description_file: Option<&Path>,
) -> Result<Filed, Failure> {
    let title = parse_title(title)?;
    let description = description_file.map(read_description).transpose()?;
    let group = caller_group()?;
    let snapshot = read_patch(source)?;
    if snapshot.trim().is_empty() {
        return Err(Failure::Usage("nothing to review".to_owned()));
    }

    submit(
        NewSession {
            filing: Filing {
                title,
                group,
                subject: Subject::Review,
            },
            snapshot,
            description,
            attachments: Vec::new(),
        },
        Vec::new(),
    )
}

fn read_description(path: &Path) -> Result<String, Failure> {
    let description = fs::read_to_string(path).map_err(|error| {
        Failure::Usage(format!(
            "--description-file: failed to read {}: {error}",
            path.display()
        ))
    })?;
    if description.trim().is_empty() {
        return Err(Failure::Usage(format!(
            "--description-file: {} is blank",
            path.display()
        )));
    }
    Ok(description)
}

fn read_patch(source: PatchSource) -> Result<String, Failure> {
    match source {
        PatchSource::WorkingTree { dir, base } => {
            working_tree_patch(&dir, &base).map_err(|error| Failure::Usage(error.to_string()))
        }
        PatchSource::File(path) => fs::read_to_string(&path)
            .map_err(|error| Failure::Usage(format!("failed to read {}: {error}", path.display()))),
        PatchSource::Stdin => {
            let mut patch = String::new();
            io::stdin()
                .read_to_string(&mut patch)
                .map_err(|error| Failure::Usage(format!("failed to read stdin: {error}")))?;
            Ok(patch)
        }
    }
}
