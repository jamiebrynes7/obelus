use std::path::PathBuf;

use crate::failure::LocalError;

pub(crate) fn require_utf8(path: PathBuf) -> Result<PathBuf, LocalError> {
    if path.to_str().is_some() {
        Ok(path)
    } else {
        Err(LocalError::NotUtf8(path))
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    use super::*;

    #[test]
    fn a_non_utf8_path_is_a_local_failure() {
        let path = PathBuf::from(OsStr::from_bytes(b"/tmp/\xff.md"));

        assert!(matches!(require_utf8(path), Err(LocalError::NotUtf8(_))));
    }

    #[test]
    fn a_utf8_path_passes_through() {
        let path = PathBuf::from("/tmp/doc.md");

        assert_eq!(require_utf8(path.clone()).unwrap(), path);
    }
}
