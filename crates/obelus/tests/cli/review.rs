use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use obelus_protocol::Subject;
use tempfile::TempDir;

use crate::support::{TestDaemon, TestDaemonExt, obelus, obelus_with_stdin, stderr};

const PATCH: &str =
    "diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-old\n+new\n";

struct Repo {
    dir: TempDir,
}

impl Repo {
    fn with_initial_commit() -> Self {
        let repo = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        repo.git(&["init", "--quiet", "--initial-branch=main"]);
        repo.write("tracked.txt", "one\n");
        repo.write("staged.txt", "one\n");
        repo.git(&["add", "--all"]);
        repo.commit("initial");
        repo
    }

    fn path(&self) -> PathBuf {
        fs::canonicalize(self.dir.path()).unwrap()
    }

    fn write(&self, file: &str, contents: &str) {
        let path = self.dir.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn commit(&self, message: &str) {
        self.git(&["commit", "--quiet", "--allow-empty", "-m", message]);
    }

    fn git(&self, args: &[&str]) -> String {
        git_in(self.dir.path(), args)
    }
}

fn git_in(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "obelus test")
        .env("GIT_AUTHOR_EMAIL", "test@obelus.invalid")
        .env("GIT_COMMITTER_NAME", "obelus test")
        .env("GIT_COMMITTER_EMAIL", "test@obelus.invalid")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", stderr(&output));
    String::from_utf8(output.stdout).unwrap()
}

fn filed_patch(daemon: &TestDaemon, output: &Output) -> String {
    assert!(output.status.success(), "{}", stderr(output));
    let [summary] = daemon.list().try_into().unwrap();
    let stdout = String::from_utf8(output.stdout.clone()).unwrap();
    assert_eq!(
        stdout,
        format!("{{\"id\":\"{}\"}}\n", summary.metadata.id.as_str())
    );
    assert_eq!(summary.metadata.filing.subject, Subject::Review);
    let snapshot = daemon
        .client()
        .get(summary.metadata.id.clone())
        .unwrap()
        .snapshot;
    assert_eq!(
        fs::read_to_string(
            daemon
                .session_dir(&summary.metadata.id)
                .join("snapshot.patch")
        )
        .unwrap(),
        snapshot
    );
    snapshot
}

fn filed_group(daemon: &TestDaemon, output: &Output) -> PathBuf {
    filed_patch(daemon, output);
    let [summary] = daemon.list().try_into().unwrap();
    summary.metadata.filing.group
}

fn assert_exits_1_filing_nothing(daemon: &TestDaemon, output: &Output, expected_stderr: &str) {
    assert_eq!(output.status.code(), Some(1), "{}", stderr(output));
    assert!(
        stderr(output).contains(expected_stderr),
        "{}",
        stderr(output)
    );
    assert!(output.stdout.is_empty());
    assert_eq!(daemon.list(), []);
    assert!(daemon.session_dir_names().is_empty());
}

fn patched_files(patch: &str) -> Vec<&str> {
    patch
        .lines()
        .filter_map(|line| line.strip_prefix("diff --git a/"))
        .map(|header| header.split_once(" b/").unwrap().0)
        .collect()
}

#[test]
fn files_staged_unstaged_and_untracked_changes_against_head() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();
    repo.write("staged.txt", "one\nstaged\n");
    repo.git(&["add", "staged.txt"]);
    repo.write("tracked.txt", "one\nunstaged\n");
    repo.write("nested/untracked.txt", "brand new\n");
    repo.write(".gitignore", "ignored.txt\n");
    repo.write("ignored.txt", "never filed\n");
    let status_before = repo.git(&["status", "--porcelain"]);

    let output = obelus(daemon.root(), &repo.path(), &["review", "--title", "Diff"]);

    let patch = filed_patch(&daemon, &output);
    assert_eq!(
        patched_files(&patch),
        [
            ".gitignore",
            "nested/untracked.txt",
            "staged.txt",
            "tracked.txt"
        ]
    );
    assert!(patch.contains("+staged\n"), "{patch}");
    assert!(patch.contains("+unstaged\n"), "{patch}");
    assert!(patch.contains("new file mode"), "{patch}");
    assert!(patch.contains("+brand new\n"), "{patch}");
    assert_eq!(repo.git(&["status", "--porcelain"]), status_before);
}

#[test]
fn files_file_contents_not_their_textconv_rendering() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();
    repo.git(&["config", "diff.shout.textconv", "tr a-z A-Z <"]);
    repo.write(".gitattributes", "*.txt diff=shout\n");
    repo.write("tracked.txt", "one\nquiet\n");

    let output = obelus(daemon.root(), &repo.path(), &["review", "--title", "Diff"]);

    let patch = filed_patch(&daemon, &output);
    assert!(patch.contains("+quiet\n"), "{patch}");
}

#[test]
fn files_changes_from_a_repo_with_a_split_index() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();
    repo.git(&["config", "core.splitIndex", "true"]);
    repo.git(&["update-index", "--split-index"]);
    repo.write("staged.txt", "one\nstaged\n");
    repo.git(&["add", "staged.txt"]);
    repo.write("untracked.txt", "new\n");

    let output = obelus(daemon.root(), &repo.path(), &["review", "--title", "Diff"]);

    let patch = filed_patch(&daemon, &output);
    assert_eq!(patched_files(&patch), ["staged.txt", "untracked.txt"]);
}

#[test]
fn files_a_moved_file_as_a_rename_even_where_git_config_turns_renames_off() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();
    repo.git(&["config", "diff.renames", "false"]);
    repo.git(&["mv", "tracked.txt", "moved.txt"]);

    let output = obelus(daemon.root(), &repo.path(), &["review", "--title", "Diff"]);

    let patch = filed_patch(&daemon, &output);
    assert!(
        patch.contains("rename from tracked.txt\nrename to moved.txt\n"),
        "{patch}"
    );
    assert!(!patch.contains("deleted file mode"), "{patch}");
}

#[test]
fn diffs_the_whole_repo_of_dir_grouped_by_the_working_directory() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();
    repo.write("tracked.txt", "one\nchanged\n");
    repo.write("sub/dir/file.txt", "new\n");
    let elsewhere = tempfile::tempdir().unwrap();

    let output = obelus(
        daemon.root(),
        elsewhere.path(),
        &[
            "review",
            "--title",
            "Diff",
            repo.path().join("sub/dir").to_str().unwrap(),
        ],
    );

    let patch = filed_patch(&daemon, &output);
    assert_eq!(patched_files(&patch), ["sub/dir/file.txt", "tracked.txt"]);
    let [summary] = daemon.list().try_into().unwrap();
    assert_eq!(
        summary.metadata.filing.group,
        fs::canonicalize(elsewhere.path()).unwrap()
    );
}

#[test]
fn groups_by_the_repository_checkout_of_a_nested_working_directory() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();
    repo.write("sub/dir/file.txt", "new\n");

    let output = obelus(
        daemon.root(),
        &repo.path().join("sub/dir"),
        &["review", "--title", "Diff"],
    );

    let patch = filed_patch(&daemon, &output);
    assert_eq!(patched_files(&patch), ["sub/dir/file.txt"]);
    let [summary] = daemon.list().try_into().unwrap();
    assert_eq!(summary.metadata.filing.group, repo.path());
}

#[test]
fn groups_a_linked_worktree_under_its_main_checkout() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();
    let elsewhere = tempfile::tempdir().unwrap();
    let worktree = fs::canonicalize(elsewhere.path()).unwrap().join("feature");
    repo.git(&[
        "worktree",
        "add",
        "--quiet",
        "-b",
        "feature",
        worktree.to_str().unwrap(),
    ]);
    fs::write(worktree.join("feature.txt"), "feature work\n").unwrap();

    let output = obelus(daemon.root(), &worktree, &["review", "--title", "Feature"]);

    assert_eq!(filed_group(&daemon, &output), repo.path());
}

fn add_submodule(superproject: &Repo, library: &Repo) -> PathBuf {
    superproject.git(&[
        "-c",
        "protocol.file.allow=always",
        "submodule",
        "add",
        "--quiet",
        library.path().to_str().unwrap(),
        "library",
    ]);
    superproject.path().join("library")
}

#[test]
fn groups_a_submodule_by_its_own_checkout() {
    let daemon = TestDaemon::start();
    let library = Repo::with_initial_commit();
    let superproject = Repo::with_initial_commit();
    let submodule = add_submodule(&superproject, &library);
    fs::write(submodule.join("tracked.txt"), "one\nchanged\n").unwrap();

    let output = obelus(daemon.root(), &submodule, &["review", "--title", "Library"]);

    assert_eq!(filed_group(&daemon, &output), submodule);
}

#[test]
fn groups_a_linked_worktree_of_a_submodule_under_the_submodule_checkout() {
    let daemon = TestDaemon::start();
    let library = Repo::with_initial_commit();
    let superproject = Repo::with_initial_commit();
    let submodule = add_submodule(&superproject, &library);
    let elsewhere = tempfile::tempdir().unwrap();
    let worktree = fs::canonicalize(elsewhere.path())
        .unwrap()
        .join("library-feature");
    git_in(
        &submodule,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().unwrap(),
        ],
    );
    fs::write(worktree.join("feature.txt"), "feature work\n").unwrap();

    let output = obelus(
        daemon.root(),
        &worktree,
        &["review", "--title", "Library feature"],
    );

    assert_eq!(filed_group(&daemon, &output), submodule);
}

#[test]
fn groups_a_worktree_of_a_bare_repository_by_the_worktree() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();
    let elsewhere = tempfile::tempdir().unwrap();
    let elsewhere = fs::canonicalize(elsewhere.path()).unwrap();
    let bare = elsewhere.join("project.git");
    let worktree = elsewhere.join("main");
    repo.git(&[
        "clone",
        "--quiet",
        "--bare",
        repo.path().to_str().unwrap(),
        bare.to_str().unwrap(),
    ]);
    git_in(
        &bare,
        &[
            "worktree",
            "add",
            "--quiet",
            worktree.to_str().unwrap(),
            "main",
        ],
    );
    fs::write(worktree.join("tracked.txt"), "one\nchanged\n").unwrap();

    let output = obelus(daemon.root(), &worktree, &["review", "--title", "Main"]);

    assert_eq!(filed_group(&daemon, &output), worktree);
}

#[test]
fn base_diffs_against_the_merge_base_with_the_ref() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();
    repo.git(&["switch", "--quiet", "--create", "feature"]);
    repo.write("feature.txt", "feature work\n");
    repo.git(&["add", "feature.txt"]);
    repo.commit("feature");
    repo.git(&["switch", "--quiet", "main"]);
    repo.write("main-only.txt", "landed on main later\n");
    repo.git(&["add", "main-only.txt"]);
    repo.commit("main moves on");
    repo.git(&["switch", "--quiet", "feature"]);
    repo.write("tracked.txt", "one\nuncommitted\n");

    let output = obelus(
        daemon.root(),
        &repo.path(),
        &["review", "--title", "Feature", "--base", "main"],
    );

    let patch = filed_patch(&daemon, &output);
    assert_eq!(patched_files(&patch), ["feature.txt", "tracked.txt"]);
}

#[test]
fn patch_from_stdin_is_filed_verbatim_outside_any_repo() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();

    let output = obelus_with_stdin(
        daemon.root(),
        workdir.path(),
        &["review", "--title", "Piped", "--patch", "-"],
        PATCH,
    );

    assert_eq!(filed_patch(&daemon, &output), PATCH);
    let [summary] = daemon.list().try_into().unwrap();
    assert_eq!(
        summary.metadata.filing.group,
        fs::canonicalize(workdir.path()).unwrap()
    );
}

#[test]
fn patch_from_a_file_is_filed_verbatim() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();
    fs::write(workdir.path().join("change.patch"), PATCH).unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["review", "--title", "From file", "--patch", "change.patch"],
    );

    assert_eq!(filed_patch(&daemon, &output), PATCH);
}

#[test]
fn a_clean_working_tree_exits_1_with_nothing_to_review() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();

    let output = obelus(daemon.root(), &repo.path(), &["review", "--title", "Diff"]);

    assert_exits_1_filing_nothing(&daemon, &output, "nothing to review");
}

#[test]
fn an_empty_patch_on_stdin_exits_1_with_nothing_to_review() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();

    let output = obelus_with_stdin(
        daemon.root(),
        workdir.path(),
        &["review", "--title", "Piped", "--patch", "-"],
        "\n",
    );

    assert_exits_1_filing_nothing(&daemon, &output, "nothing to review");
}

#[test]
fn a_directory_outside_a_git_repo_exits_1_with_gits_error() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["review", "--title", "Diff"],
    );

    assert_exits_1_filing_nothing(&daemon, &output, "not a git repository");
}

#[test]
fn a_failing_git_exits_1_with_gits_error() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();
    repo.write("tracked.txt", "one\nchanged\n");

    let output = obelus(
        daemon.root(),
        &repo.path(),
        &["review", "--title", "Diff", "--base", "no-such-ref"],
    );

    assert_exits_1_filing_nothing(&daemon, &output, "Not a valid object name no-such-ref");
}

#[test]
fn a_base_sharing_no_history_exits_1_naming_the_ref() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();
    repo.git(&["switch", "--quiet", "--orphan", "unrelated"]);
    repo.commit("unrelated root");
    repo.git(&["switch", "--quiet", "main"]);
    repo.write("tracked.txt", "one\nchanged\n");

    let output = obelus(
        daemon.root(),
        &repo.path(),
        &["review", "--title", "Diff", "--base", "unrelated"],
    );

    assert_exits_1_filing_nothing(
        &daemon,
        &output,
        "HEAD has no common ancestor with unrelated",
    );
}

#[test]
fn a_missing_dir_exits_1_naming_it() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["review", "--title", "Diff", "no-such-dir"],
    );

    assert_exits_1_filing_nothing(&daemon, &output, "no-such-dir: no such directory");
}

#[test]
fn a_missing_patch_file_exits_1_naming_it() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["review", "--title", "Diff", "--patch", "missing.patch"],
    );

    assert_exits_1_filing_nothing(&daemon, &output, "missing.patch");
}

#[test]
fn base_and_patch_together_exit_1() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();

    let output = obelus(
        daemon.root(),
        &repo.path(),
        &[
            "review", "--title", "Diff", "--base", "main", "--patch", "x.patch",
        ],
    );

    assert_exits_1_filing_nothing(&daemon, &output, "--patch");
}

#[test]
fn dir_and_patch_together_exit_1() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();
    fs::write(workdir.path().join("change.patch"), PATCH).unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["review", "--title", "Diff", "--patch", "change.patch", "."],
    );

    assert_exits_1_filing_nothing(&daemon, &output, "--patch");
}

#[test]
fn a_blank_title_exits_1_and_files_nothing() {
    let daemon = TestDaemon::start();
    let repo = Repo::with_initial_commit();
    repo.write("tracked.txt", "one\nchanged\n");

    let output = obelus(daemon.root(), &repo.path(), &["review", "--title", " "]);

    assert_exits_1_filing_nothing(&daemon, &output, "--title");
}

#[test]
fn a_description_file_is_filed_with_the_review() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();
    fs::write(workdir.path().join("change.patch"), PATCH).unwrap();
    fs::write(
        workdir.path().join("description.md"),
        "# Why\n\nStart with `a.txt`.\n",
    )
    .unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &[
            "review",
            "--title",
            "Described",
            "--patch",
            "change.patch",
            "--description-file",
            "description.md",
        ],
    );

    assert_eq!(filed_patch(&daemon, &output), PATCH);
    let [summary] = daemon.list().try_into().unwrap();
    assert_eq!(
        daemon
            .client()
            .get(summary.metadata.id)
            .unwrap()
            .description
            .map(String::from)
            .as_deref(),
        Some("# Why\n\nStart with `a.txt`.\n")
    );
}

#[test]
fn a_review_filed_without_a_description_file_has_no_description() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();

    let output = obelus_with_stdin(
        daemon.root(),
        workdir.path(),
        &["review", "--title", "Piped", "--patch", "-"],
        PATCH,
    );

    assert_eq!(filed_patch(&daemon, &output), PATCH);
    let [summary] = daemon.list().try_into().unwrap();
    assert_eq!(
        daemon
            .client()
            .get(summary.metadata.id)
            .unwrap()
            .description,
        None
    );
}

#[test]
fn a_missing_description_file_exits_1_naming_it() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();
    fs::write(workdir.path().join("change.patch"), PATCH).unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &[
            "review",
            "--title",
            "Diff",
            "--patch",
            "change.patch",
            "--description-file",
            "missing.md",
        ],
    );

    assert_exits_1_filing_nothing(
        &daemon,
        &output,
        "--description-file: failed to read missing.md",
    );
}

#[test]
fn a_blank_description_file_exits_1_and_files_nothing() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();
    fs::write(workdir.path().join("change.patch"), PATCH).unwrap();
    fs::write(workdir.path().join("blank.md"), " \n\n").unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &[
            "review",
            "--title",
            "Diff",
            "--patch",
            "change.patch",
            "--description-file",
            "blank.md",
        ],
    );

    assert_exits_1_filing_nothing(&daemon, &output, "--description-file: blank.md is blank");
}
