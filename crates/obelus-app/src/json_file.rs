use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use obelus_protocol::create_owner_only_dir;
use serde::Serialize;
use serde::de::DeserializeOwned;

#[derive(Debug, thiserror::Error)]
pub enum ReadJsonError {
    #[error("failed to read {}: {source}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("failed to parse {}: {source}", path.display())]
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },
}

pub fn read_json_file<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, ReadJsonError> {
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(ReadJsonError::Read {
                path: path.to_owned(),
                source,
            });
        }
    };
    serde_json::from_str(&contents)
        .map(Some)
        .map_err(|source| ReadJsonError::Parse {
            path: path.to_owned(),
            source,
        })
}

pub fn write_json_file<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        create_owner_only_dir(parent)?;
    }
    let contents = serde_json::to_vec(value).map_err(io::Error::other)?;
    let staged = path.with_extension("json.tmp");
    let written = write_synced(&staged, &contents).and_then(|()| fs::rename(&staged, path));
    if written.is_err() {
        let _ignored_as_the_write_error_says_more = fs::remove_file(&staged);
    }
    written
}

fn write_synced(path: &Path, contents: &[u8]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(contents)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use serde::Deserialize;

    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Sample {
        value: u32,
    }

    #[test]
    fn a_written_value_reads_back_as_itself() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.json");

        write_json_file(&path, &Sample { value: 7 }).unwrap();

        assert_eq!(read_json_file(&path).unwrap(), Some(Sample { value: 7 }));
    }

    #[test]
    fn writing_creates_a_missing_directory_readable_only_by_its_owner() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("obelus");

        write_json_file(&root.join("sample.json"), &Sample { value: 1 }).unwrap();

        let mode = fs::metadata(&root).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700);
    }

    #[test]
    fn a_missing_file_reads_as_nothing() {
        let dir = tempfile::tempdir().unwrap();

        let read = read_json_file::<Sample>(&dir.path().join("sample.json")).unwrap();

        assert_eq!(read, None);
    }

    #[test]
    fn a_malformed_file_is_a_parse_error_naming_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.json");
        fs::write(&path, r#"{"value": "seven"}"#).unwrap();

        let error = read_json_file::<Sample>(&path).unwrap_err();

        assert!(matches!(error, ReadJsonError::Parse { .. }), "{error:?}");
        assert!(error.to_string().contains("sample.json"), "{error}");
    }

    #[test]
    fn an_unreadable_path_is_a_read_error() {
        let dir = tempfile::tempdir().unwrap();

        let error = read_json_file::<Sample>(dir.path()).unwrap_err();

        assert!(matches!(error, ReadJsonError::Read { .. }), "{error:?}");
    }
}
