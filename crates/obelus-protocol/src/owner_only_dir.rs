use std::fs::DirBuilder;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

const OWNER_ONLY_DIR_MODE: u32 = 0o700;

pub fn create_owner_only_dir(path: &Path) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(OWNER_ONLY_DIR_MODE)
        .create(path)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn every_directory_it_creates_is_readable_only_by_its_owner() {
        let parent = tempfile::tempdir().unwrap();
        let root = parent.path().join("obelus");
        let sessions = root.join("sessions");

        create_owner_only_dir(&sessions).unwrap();

        for dir in [&root, &sessions] {
            let mode = fs::metadata(dir).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700, "{}", dir.display());
        }
    }
}
