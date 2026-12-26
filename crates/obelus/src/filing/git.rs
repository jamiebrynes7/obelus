use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

const INHERITED_REPOSITORY_OVERRIDES: [&str; 7] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_PREFIX",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
];

pub(crate) fn resolve_group(working_dir: &Path) -> PathBuf {
    let Ok(toplevel) = toplevel(working_dir) else {
        return working_dir.to_path_buf();
    };
    main_checkout(&toplevel).unwrap_or(toplevel)
}

fn main_checkout(worktree: &Path) -> Option<PathBuf> {
    let common_dir = Git::new(worktree)
        .line(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .map(PathBuf::from)
        .ok()?;
    if let Ok(configured_worktree) = toplevel(&common_dir) {
        return Some(configured_worktree);
    }
    if common_dir.file_name()? != ".git" {
        return None;
    }
    common_dir.parent().map(Path::to_path_buf)
}

fn toplevel(dir: &Path) -> Result<PathBuf, GitError> {
    Git::new(dir)
        .line(["rev-parse", "--show-toplevel"])
        .map(PathBuf::from)
}

pub(crate) enum DiffBase {
    Head,
    MergeBaseWith(String),
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum GitError {
    #[error("{0}: no such directory")]
    NoSuchDirectory(PathBuf),
    #[error("failed to run `git {command}`: {source}")]
    Spawn { command: String, source: io::Error },
    #[error("`git {command}` failed ({status}): {stderr}")]
    Failed {
        command: String,
        status: ExitStatus,
        stderr: String,
    },
    #[error("HEAD has no common ancestor with {reference}")]
    NoMergeBase { reference: String },
    #[error("`git {command}` printed output that is not valid UTF-8")]
    NotUtf8 { command: String },
    #[error("failed to prepare a scratch git index: {0}")]
    ScratchIndex(io::Error),
}

pub(crate) fn working_tree_patch(dir: &Path, base: &DiffBase) -> Result<String, GitError> {
    if !dir.is_dir() {
        return Err(GitError::NoSuchDirectory(dir.to_path_buf()));
    }
    let toplevel = toplevel(dir)?;
    let repo = Git::new(&toplevel);
    let base_commit = match base {
        DiffBase::Head => repo.line(["rev-parse", "--verify", "HEAD^{commit}"])?,
        DiffBase::MergeBaseWith(reference) => merge_base(&repo, reference)?,
    };
    let scratch = tempfile::tempdir().map_err(GitError::ScratchIndex)?;
    let scratch_index = scratch.path().join("index");
    let real_index = repo.line(["rev-parse", "--path-format=absolute", "--git-path", "index"])?;
    if Path::new(&real_index).exists() {
        fs::copy(&real_index, &scratch_index).map_err(GitError::ScratchIndex)?;
    }

    let staged = repo.with_index(&scratch_index);
    staged.text(["add", "--all"])?;
    staged.text([
        "diff",
        "--cached",
        "--no-color",
        "--no-ext-diff",
        "--no-textconv",
        "--no-relative",
        "--find-renames",
        "--submodule=short",
        "--src-prefix=a/",
        "--dst-prefix=b/",
        &base_commit,
        "--",
    ])
}

fn merge_base(repo: &Git, reference: &str) -> Result<String, GitError> {
    match repo.line(["merge-base", "--end-of-options", reference, "HEAD"]) {
        Err(GitError::Failed { status, stderr, .. })
            if status.code() == Some(1) && stderr.is_empty() =>
        {
            Err(GitError::NoMergeBase {
                reference: reference.to_owned(),
            })
        }
        result => result,
    }
}

struct Git<'a> {
    dir: &'a Path,
    index: Option<&'a Path>,
}

impl<'a> Git<'a> {
    fn new(dir: &'a Path) -> Self {
        Self { dir, index: None }
    }

    fn with_index(&self, index: &'a Path) -> Self {
        Self {
            dir: self.dir,
            index: Some(index),
        }
    }

    fn line<'arg>(&self, args: impl IntoIterator<Item = &'arg str>) -> Result<String, GitError> {
        let mut output = self.text(args)?;
        output.truncate(output.trim_end_matches('\n').len());
        Ok(output)
    }

    fn text<'arg>(&self, args: impl IntoIterator<Item = &'arg str>) -> Result<String, GitError> {
        let args: Vec<&str> = args.into_iter().collect();
        let command = args.join(" ");
        let mut git = Command::new("git");
        git.args(&args).current_dir(self.dir).stdin(Stdio::null());
        for variable in INHERITED_REPOSITORY_OVERRIDES {
            git.env_remove(variable);
        }
        if let Some(index) = self.index {
            git.env("GIT_INDEX_FILE", OsStr::new(index));
        }
        let output = git.output().map_err(|source| GitError::Spawn {
            command: command.clone(),
            source,
        })?;
        if !output.status.success() {
            return Err(GitError::Failed {
                command,
                status: output.status,
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            });
        }
        String::from_utf8(output.stdout).map_err(|_| GitError::NotUtf8 { command })
    }
}
