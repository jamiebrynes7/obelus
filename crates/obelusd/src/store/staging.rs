use std::ffi::{OsStr, OsString};
use std::fs::{self, DirEntry, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub struct StagedDirectory {
    staging: PathBuf,
    target: PathBuf,
    subdirectories: Vec<PathBuf>,
}

impl StagedDirectory {
    pub fn begin(target: &Path) -> io::Result<Self> {
        let staging = staging_path(target)?;
        if target.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("{} already exists", target.display()),
            ));
        }
        if staging.exists() {
            fs::remove_dir_all(&staging)?;
        }
        fs::create_dir(&staging)?;
        Ok(Self {
            staging,
            target: target.to_path_buf(),
            subdirectories: Vec::new(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.staging
    }

    pub fn create_subdirectory(&mut self, path: &Path) -> io::Result<()> {
        if path.parent() != Some(self.staging.as_path()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "{} is not directly inside {}",
                    path.display(),
                    self.staging.display()
                ),
            ));
        }
        fs::create_dir(path)?;
        self.subdirectories.push(path.to_path_buf());
        Ok(())
    }

    pub fn commit(self) -> io::Result<()> {
        let result = self.sync_and_rename();
        if result.is_err() {
            discard_staging(&self.staging);
        }
        result
    }

    pub fn discard(self) {
        discard_staging(&self.staging);
    }

    fn sync_and_rename(&self) -> io::Result<()> {
        for subdirectory in &self.subdirectories {
            File::open(subdirectory)?.sync_all()?;
        }
        File::open(&self.staging)?.sync_all()?;
        if self.target.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("{} already exists", self.target.display()),
            ));
        }
        fs::rename(&self.staging, &self.target)?;
        sync_parent_after_commit(&self.target);
        Ok(())
    }
}

pub fn write_staged_file(path: &Path, contents: &[u8]) -> io::Result<()> {
    let mut handle = File::create_new(path)?;
    let written = handle.write_all(contents).and_then(|()| handle.sync_all());
    if written.is_err() {
        discard_staged_file(path);
    }
    written
}

pub fn write_new_file_atomically(target: &Path, contents: &[u8]) -> io::Result<()> {
    let staging = staging_path(target)?;
    let result = stage_file_and_link(&staging, target, contents);
    discard_staged_file(&staging);
    result
}

pub fn replace_file_atomically(target: &Path, contents: &[u8]) -> io::Result<()> {
    let staging = staging_path(target)?;
    discard_staged_file(&staging);
    write_staged_file(&staging, contents)?;
    if let Err(error) = fs::rename(&staging, target) {
        discard_staged_file(&staging);
        return Err(error);
    }
    sync_parent_after_commit(target);
    Ok(())
}

pub fn remove_directory_atomically(target: &Path) -> io::Result<()> {
    let staging = staging_path(target)?;
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    fs::rename(target, &staging)?;
    sync_parent_after_commit(target);
    discard_staging(&staging);
    Ok(())
}

const STAGING_PREFIX: &str = ".staging-";

fn is_staging_entry(name: &OsStr) -> bool {
    name.as_encoded_bytes()
        .starts_with(STAGING_PREFIX.as_bytes())
}

pub struct StrayStaging(PathBuf);

impl StrayStaging {
    pub fn recognise(entry: &DirEntry) -> Option<Self> {
        is_staging_entry(&entry.file_name()).then(|| Self(entry.path()))
    }

    pub fn discard(self) {
        let path = self.0;
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_dir() => discard_staging(&path),
            Ok(_) => discard_staged_file(&path),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => tracing::warn!(
                staging = %path.display(),
                %error,
                "failed to inspect stray staging"
            ),
        }
    }
}

pub fn discard_stray_staging_in(dir: &Path) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            tracing::warn!(
                dir = %dir.display(),
                %error,
                "failed to look for stray staging"
            );
            return;
        }
    };
    for entry in entries {
        match entry.as_ref().map(StrayStaging::recognise) {
            Ok(Some(stray)) => stray.discard(),
            Ok(None) => {}
            Err(error) => tracing::warn!(
                dir = %dir.display(),
                %error,
                "failed to read an entry while looking for stray staging"
            ),
        }
    }
}

fn staging_path(target: &Path) -> io::Result<PathBuf> {
    let (Some(parent), Some(name)) = (target.parent(), target.file_name()) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{} has no parent directory", target.display()),
        ));
    };
    let mut staging_name = OsString::from(STAGING_PREFIX);
    staging_name.push(name);
    Ok(parent.join(staging_name))
}

fn stage_file_and_link(staging: &Path, target: &Path, contents: &[u8]) -> io::Result<()> {
    discard_staged_file(staging);
    write_staged_file(staging, contents)?;
    fs::hard_link(staging, target)?;
    sync_parent_after_commit(target);
    Ok(())
}

fn sync_parent_after_commit(target: &Path) {
    let Some(parent) = target.parent() else {
        return;
    };
    if let Err(error) = File::open(parent).and_then(|parent| parent.sync_all()) {
        tracing::warn!(
            target = %target.display(),
            parent = %parent.display(),
            %error,
            "committed but failed to sync the parent directory"
        );
    }
}

fn discard_staging(staging: &Path) {
    if !staging.exists() {
        return;
    }
    if let Err(error) = fs::remove_dir_all(staging) {
        tracing::warn!(
            staging = %staging.display(),
            %error,
            "failed to remove the staging directory"
        );
    }
}

fn discard_staged_file(staging: &Path) {
    match fs::remove_file(staging) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => tracing::warn!(
            staging = %staging.display(),
            %error,
            "failed to remove the staging file"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_every_file_and_leaves_only_the_target() {
        let parent = tempfile::tempdir().unwrap();
        let target = parent.path().join("ob-abc123");

        let staged = StagedDirectory::begin(&target).unwrap();
        write_staged_file(&staged.path().join("a.json"), b"{}").unwrap();
        write_staged_file(&staged.path().join("b.md"), b"# b").unwrap();
        staged.commit().unwrap();

        assert_eq!(fs::read(target.join("a.json")).unwrap(), b"{}");
        assert_eq!(fs::read(target.join("b.md")).unwrap(), b"# b");
        let entries: Vec<_> = fs::read_dir(parent.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(entries, ["ob-abc123"]);
    }

    #[test]
    fn replaces_a_stray_staging_directory_from_an_interrupted_write() {
        let parent = tempfile::tempdir().unwrap();
        let target = parent.path().join("ob-abc123");
        let stray = parent.path().join(".staging-ob-abc123");
        fs::create_dir(&stray).unwrap();
        fs::write(stray.join("half-written"), b"x").unwrap();

        let staged = StagedDirectory::begin(&target).unwrap();
        write_staged_file(&staged.path().join("a.json"), b"{}").unwrap();
        staged.commit().unwrap();

        assert!(!stray.exists());
        assert!(!target.join("half-written").exists());
    }

    #[test]
    fn refuses_a_target_that_already_exists_even_if_empty() {
        let parent = tempfile::tempdir().unwrap();
        let target = parent.path().join("ob-abc123");
        fs::create_dir(&target).unwrap();

        let result = StagedDirectory::begin(&target);

        assert_eq!(
            result.err().map(|error| error.kind()),
            Some(io::ErrorKind::AlreadyExists)
        );
        assert!(!parent.path().join(".staging-ob-abc123").exists());
    }

    #[test]
    fn committing_onto_a_target_created_meanwhile_refuses_and_leaves_nothing_staged() {
        let parent = tempfile::tempdir().unwrap();
        let target = parent.path().join("ob-abc123");
        let staged = StagedDirectory::begin(&target).unwrap();
        write_staged_file(&staged.path().join("a.json"), b"{}").unwrap();
        fs::create_dir(&target).unwrap();

        let result = staged.commit();

        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        assert!(!target.join("a.json").exists());
        assert!(!parent.path().join(".staging-ob-abc123").exists());
    }

    #[test]
    fn a_staged_directory_is_invisible_at_its_target_until_committed() {
        let parent = tempfile::tempdir().unwrap();
        let target = parent.path().join("ob-abc123");
        let mut staged = StagedDirectory::begin(&target).unwrap();
        let attachments = staged.path().join("attachments");
        staged.create_subdirectory(&attachments).unwrap();
        write_staged_file(&attachments.join("0"), b"bytes").unwrap();

        assert!(!target.exists());
        staged.commit().unwrap();

        assert_eq!(fs::read(target.join("attachments/0")).unwrap(), b"bytes");
        let entries: Vec<_> = fs::read_dir(parent.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(entries, ["ob-abc123"]);
    }

    #[test]
    fn a_subdirectory_outside_the_staging_directory_is_refused() {
        let parent = tempfile::tempdir().unwrap();
        let mut staged = StagedDirectory::begin(&parent.path().join("ob-abc123")).unwrap();

        let outside = parent.path().join("elsewhere");
        let result = staged.create_subdirectory(&outside);

        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidInput);
        assert!(!outside.exists());
    }

    #[test]
    fn a_discarded_staged_directory_leaves_nothing_behind() {
        let parent = tempfile::tempdir().unwrap();
        let staged = StagedDirectory::begin(&parent.path().join("ob-abc123")).unwrap();
        write_staged_file(&staged.path().join("a.json"), b"{}").unwrap();

        staged.discard();

        assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 0);
    }

    #[test]
    fn writes_the_file_and_leaves_only_the_target() {
        let parent = tempfile::tempdir().unwrap();
        let target = parent.path().join("decision.json");

        write_new_file_atomically(&target, b"{}").unwrap();

        assert_eq!(fs::read(&target).unwrap(), b"{}");
        let entries: Vec<_> = fs::read_dir(parent.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(entries, ["decision.json"]);
    }

    #[test]
    fn overwrites_a_stray_staging_file_from_an_interrupted_write() {
        let parent = tempfile::tempdir().unwrap();
        let target = parent.path().join("decision.json");
        fs::write(parent.path().join(".staging-decision.json"), b"half").unwrap();

        write_new_file_atomically(&target, b"{}").unwrap();

        assert_eq!(fs::read(&target).unwrap(), b"{}");
        assert!(!parent.path().join(".staging-decision.json").exists());
    }

    #[test]
    fn refuses_a_target_that_already_exists() {
        let parent = tempfile::tempdir().unwrap();
        let target = parent.path().join("decision.json");
        fs::write(&target, b"first").unwrap();

        let result = write_new_file_atomically(&target, b"second");

        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&target).unwrap(), b"first");
        assert!(!parent.path().join(".staging-decision.json").exists());
    }

    #[test]
    fn replacing_a_file_swaps_its_contents_and_leaves_only_the_target() {
        let parent = tempfile::tempdir().unwrap();
        let target = parent.path().join("session.json");
        fs::write(&target, b"first").unwrap();
        fs::write(parent.path().join(".staging-session.json"), b"half").unwrap();

        replace_file_atomically(&target, b"second").unwrap();

        assert_eq!(fs::read(&target).unwrap(), b"second");
        let entries: Vec<_> = fs::read_dir(parent.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(entries, ["session.json"]);
    }

    #[test]
    fn replacing_a_file_in_a_missing_directory_fails_and_creates_nothing() {
        let parent = tempfile::tempdir().unwrap();
        let target = parent.path().join("gone").join("session.json");

        let result = replace_file_atomically(&target, b"second");

        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::NotFound);
        assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 0);
    }

    #[test]
    fn discarding_stray_staging_entries_removes_staged_directories_and_files_only() {
        let parent = tempfile::tempdir().unwrap();
        let staged_dir = parent.path().join(".staging-ob-abc123");
        fs::create_dir(&staged_dir).unwrap();
        fs::write(staged_dir.join("half-written"), b"x").unwrap();
        fs::write(parent.path().join(".staging-decision.json"), b"half").unwrap();
        fs::create_dir(parent.path().join("ob-def456")).unwrap();
        fs::write(parent.path().join("decision.json"), b"{}").unwrap();

        discard_stray_staging_in(parent.path());

        let mut entries: Vec<_> = fs::read_dir(parent.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        entries.sort();
        assert_eq!(entries, ["decision.json", "ob-def456"]);
    }

    #[test]
    fn removing_a_directory_leaves_nothing_behind() {
        let parent = tempfile::tempdir().unwrap();
        let target = parent.path().join("ob-abc123");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("a.json"), b"{}").unwrap();

        remove_directory_atomically(&target).unwrap();

        assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 0);
    }

    #[test]
    fn removing_a_directory_replaces_a_stray_staging_directory_of_the_same_name() {
        let parent = tempfile::tempdir().unwrap();
        let target = parent.path().join("ob-abc123");
        fs::create_dir(&target).unwrap();
        let stray = parent.path().join(".staging-ob-abc123");
        fs::create_dir(&stray).unwrap();
        fs::write(stray.join("half-written"), b"x").unwrap();

        remove_directory_atomically(&target).unwrap();

        assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 0);
    }

    #[test]
    fn removing_a_missing_directory_is_an_error() {
        let parent = tempfile::tempdir().unwrap();

        let result = remove_directory_atomically(&parent.path().join("ob-abc123"));

        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn recognises_the_staging_name_of_a_target_and_nothing_else() {
        let target = Path::new("/sessions/ob-abc123");
        let staging = staging_path(target).unwrap();

        assert!(is_staging_entry(staging.file_name().unwrap()));
        assert!(!is_staging_entry(target.file_name().unwrap()));
    }
}
