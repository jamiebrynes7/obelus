use std::path::PathBuf;

use obelus_protocol::Title;

use crate::failure::Failure;

pub fn parse_title(title: String) -> Result<Title, Failure> {
    Title::try_from(title).map_err(|error| Failure::Usage(format!("--title: {error}")))
}

pub fn require_utf8(path: PathBuf) -> Result<PathBuf, Failure> {
    if path.to_str().is_some() {
        Ok(path)
    } else {
        Err(Failure::Usage(format!(
            "{} is not valid UTF-8 and cannot be filed",
            path.display()
        )))
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    use super::*;

    #[test]
    fn a_non_utf8_path_is_a_usage_failure() {
        let path = PathBuf::from(OsStr::from_bytes(b"/tmp/\xff.md"));

        assert!(matches!(require_utf8(path), Err(Failure::Usage(_))));
    }

    #[test]
    fn a_utf8_path_passes_through() {
        let path = PathBuf::from("/tmp/doc.md");

        assert_eq!(require_utf8(path.clone()).unwrap(), path);
    }
}
