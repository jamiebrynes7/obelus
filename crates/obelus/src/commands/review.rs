use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use clap::Args;
use obelus_protocol::{Description, Filing, NewSession, Subject, Title};

use crate::commands::submit::{caller_group, submit};
use crate::failure::{Failure, LocalError};
use crate::git::{DiffBase, working_tree_patch};
use crate::output::Filed;

#[derive(Args)]
pub(crate) struct ReviewArgs {
    #[arg(long, help = "What is under review, shown in the queue")]
    title: Title,
    #[arg(
        long,
        value_name = "REF",
        conflicts_with = "patch",
        help = "Diff the working tree against its merge-base with REF instead of HEAD"
    )]
    base: Option<String>,
    #[arg(
        long,
        value_name = "FILE|-",
        help = "File this unified diff, read from FILE or from stdin for -, instead of running git"
    )]
    patch: Option<PathBuf>,
    #[arg(
        long,
        value_name = "FILE",
        help = "Markdown shown to the reviewer above the diff: what changed and why, where to start, what to look at closely"
    )]
    description_file: Option<PathBuf>,
    #[arg(
        default_value = ".",
        conflicts_with = "patch",
        help = "Directory in the repository to diff"
    )]
    dir: PathBuf,
}

enum PatchSource {
    WorkingTree { dir: PathBuf, base: DiffBase },
    File(PathBuf),
    Stdin,
}

impl PatchSource {
    fn new(patch: Option<PathBuf>, base: Option<String>, dir: PathBuf) -> Self {
        match (patch, base) {
            (Some(patch), _) if patch.as_os_str() == "-" => Self::Stdin,
            (Some(patch), _) => Self::File(patch),
            (None, Some(reference)) => Self::WorkingTree {
                dir,
                base: DiffBase::MergeBaseWith(reference),
            },
            (None, None) => Self::WorkingTree {
                dir,
                base: DiffBase::Head,
            },
        }
    }

    fn read(self) -> Result<String, LocalError> {
        match self {
            Self::WorkingTree { dir, base } => Ok(working_tree_patch(&dir, &base)?),
            Self::File(path) => {
                fs::read_to_string(&path).map_err(|source| LocalError::Unreadable { path, source })
            }
            Self::Stdin => {
                let mut patch = String::new();
                io::stdin()
                    .read_to_string(&mut patch)
                    .map_err(LocalError::UnreadableStdin)?;
                Ok(patch)
            }
        }
    }
}

pub(crate) fn review(args: ReviewArgs) -> Result<Filed, Failure> {
    let ReviewArgs {
        title,
        base,
        patch,
        description_file,
        dir,
    } = args;
    let description = description_file
        .as_deref()
        .map(read_description)
        .transpose()?;
    let group = caller_group()?;
    let snapshot = PatchSource::new(patch, base, dir).read()?;
    if snapshot.trim().is_empty() {
        return Err(LocalError::NothingToReview.into());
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

fn read_description(path: &Path) -> Result<Description, LocalError> {
    let description =
        fs::read_to_string(path).map_err(|source| LocalError::UnreadableDescription {
            path: path.to_path_buf(),
            source,
        })?;
    Description::try_from(description).map_err(|source| LocalError::BlankDescription {
        path: path.to_path_buf(),
        source,
    })
}
