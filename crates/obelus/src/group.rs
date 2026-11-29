use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub fn resolve_group(working_dir: &Path) -> PathBuf {
    git_toplevel(working_dir).unwrap_or_else(|| working_dir.to_path_buf())
}

fn git_toplevel(working_dir: &Path) -> Option<PathBuf> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(working_dir)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let toplevel = String::from_utf8(output.stdout).ok()?;
    let toplevel = toplevel.trim_end_matches('\n');
    (!toplevel.is_empty()).then(|| PathBuf::from(toplevel))
}
