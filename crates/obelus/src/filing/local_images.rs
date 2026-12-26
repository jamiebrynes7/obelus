use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use obelus_protocol::{
    AttachmentData, AttachmentDeclaration, AttachmentDetails, AttachmentKind, MAX_REQUEST_BYTES,
    Request, SessionId, UnusableAttachment,
};

pub(crate) struct LocalImage {
    pub(crate) name: String,
    pub(crate) data: AttachmentData,
}

impl LocalImage {
    pub(crate) fn read(doc_dir: &Path, reference: String) -> Result<Self, BadReference> {
        match Self::read_data(doc_dir, &reference) {
            Ok(data) => Ok(Self {
                name: reference,
                data,
            }),
            Err(problem) => Err(BadReference { reference, problem }),
        }
    }

    fn read_data(doc_dir: &Path, reference: &str) -> Result<AttachmentData, Problem> {
        let path = resolve(doc_dir, reference)?;
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(Problem::Missing(path));
            }
            Err(error) => return Err(Problem::Unreadable(path, error)),
        };
        AttachmentDetails::inspect(AttachmentKind::Image, &bytes).map_err(Problem::Unusable)?;
        let data = AttachmentData::new(bytes);
        let request_bytes = attach_request_bytes(reference, &data);
        if request_bytes > MAX_REQUEST_BYTES {
            return Err(Problem::TooLarge { request_bytes });
        }
        Ok(data)
    }

    pub(crate) fn declaration(&self) -> AttachmentDeclaration {
        AttachmentDeclaration {
            name: self.name.clone(),
            kind: AttachmentKind::Image,
        }
    }
}

#[derive(Debug)]
pub(crate) struct BadReference {
    reference: String,
    problem: Problem,
}

#[derive(Debug)]
pub(crate) struct BadReferences(Vec<BadReference>);

impl BadReferences {
    pub(crate) fn new(bad: Vec<BadReference>) -> Option<Self> {
        (!bad.is_empty()).then_some(Self(bad))
    }
}

impl fmt::Display for BadReferences {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} of its local images cannot be attached:",
            self.0.len()
        )?;
        self.0.iter().try_for_each(|bad| write!(f, "\n  {bad}"))
    }
}

#[derive(Debug)]
enum Problem {
    EmptyPath,
    Missing(PathBuf),
    Unreadable(PathBuf, io::Error),
    Unusable(UnusableAttachment),
    TooLarge { request_bytes: usize },
}

impl fmt::Display for BadReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reference = &self.reference;
        match &self.problem {
            Problem::EmptyPath => write!(f, "{reference:?}: empty image path"),
            Problem::Missing(path) => write!(f, "{reference}: missing ({})", path.display()),
            Problem::Unreadable(path, error) => {
                write!(f, "{reference}: unreadable ({}): {error}", path.display())
            }
            Problem::Unusable(unusable) => write!(f, "{reference}: {unusable}"),
            Problem::TooLarge { request_bytes } => write!(
                f,
                "{reference}: too large: attaching it takes {request_bytes} bytes, over the {MAX_REQUEST_BYTES} byte request limit"
            ),
        }
    }
}

fn resolve(doc_dir: &Path, reference: &str) -> Result<PathBuf, Problem> {
    let encoded_path = without_query_or_fragment(reference);
    if encoded_path.is_empty() {
        return Err(Problem::EmptyPath);
    }
    let decoded = percent_decode(encoded_path);
    let path = Path::new(OsStr::from_bytes(&decoded));
    if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        Ok(doc_dir.join(path))
    }
}

fn without_query_or_fragment(reference: &str) -> &str {
    reference
        .find(['?', '#'])
        .map_or(reference, |query_or_fragment| {
            &reference[..query_or_fragment]
        })
}

fn percent_decode(encoded: &str) -> Vec<u8> {
    let bytes = encoded.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let escaped = bytes
            .get(index + 1..index + 3)
            .filter(|_| bytes[index] == b'%')
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                decoded.push(byte);
                index += 3;
            }
            None => {
                decoded.push(bytes[index]);
                index += 1;
            }
        }
    }
    decoded
}

fn attach_request_bytes(name: &str, data: &AttachmentData) -> usize {
    let any_id = SessionId::from_random_bytes([0; SessionId::RANDOM_BYTES]);
    let request = Request::Attach {
        id: any_id,
        name: name.to_owned(),
        data: data.clone(),
    };
    serde_json::to_vec(&request)
        .expect("an attach request serializes to JSON infallibly")
        .len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_escapes_are_decoded_and_anything_else_is_kept() {
        assert_eq!(percent_decode("my%20shot.png"), b"my shot.png");
        assert_eq!(percent_decode("caf%C3%A9.png"), "café.png".as_bytes());
        assert_eq!(percent_decode("100%.png"), b"100%.png");
        assert_eq!(percent_decode("%zz%2"), b"%zz%2");
        assert_eq!(percent_decode("%2541"), b"%41");
    }

    #[test]
    fn a_relative_reference_resolves_against_the_doc_directory_and_an_absolute_one_does_not() {
        let doc_dir = Path::new("/repo/docs");

        assert_eq!(
            resolve(doc_dir, "shots/a%20b.png").ok(),
            Some(PathBuf::from("/repo/docs/shots/a b.png"))
        );
        assert_eq!(
            resolve(doc_dir, "../c.png").ok(),
            Some(PathBuf::from("/repo/docs/../c.png"))
        );
        assert_eq!(
            resolve(doc_dir, "/tmp/d.png").ok(),
            Some(PathBuf::from("/tmp/d.png"))
        );
    }

    #[test]
    fn a_query_or_fragment_is_not_part_of_the_path_but_an_encoded_one_is() {
        let doc_dir = Path::new("/repo/docs");

        assert_eq!(
            resolve(doc_dir, "a.png?raw=true").ok(),
            Some(PathBuf::from("/repo/docs/a.png"))
        );
        assert_eq!(
            resolve(doc_dir, "a.png#gh-dark-mode-only").ok(),
            Some(PathBuf::from("/repo/docs/a.png"))
        );
        assert_eq!(
            resolve(doc_dir, "/tmp/b.png#x?y").ok(),
            Some(PathBuf::from("/tmp/b.png"))
        );
        assert_eq!(
            resolve(doc_dir, "what%3F%23.png").ok(),
            Some(PathBuf::from("/repo/docs/what?#.png"))
        );
    }

    #[test]
    fn a_reference_with_no_path_is_an_empty_path() {
        let doc_dir = Path::new("/repo/docs");

        for pathless in ["", "?raw=true", "#top"] {
            assert!(
                matches!(resolve(doc_dir, pathless), Err(Problem::EmptyPath)),
                "{pathless}"
            );
        }
    }

    #[test]
    fn the_attach_request_size_counts_the_encoded_bytes_and_the_envelope() {
        let data = AttachmentData::new(vec![0; 3]);

        assert_eq!(
            attach_request_bytes("a.png", &data),
            r#"{"type":"attach","id":"ob-aaaaaa","name":"a.png","data":"AAAA"}"#.len()
        );
    }
}
