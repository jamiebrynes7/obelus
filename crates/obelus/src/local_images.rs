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

const IMAGE: AttachmentKind = AttachmentKind::Image;

pub struct LocalImage {
    pub name: String,
    pub data: AttachmentData,
}

impl LocalImage {
    pub fn declaration(&self) -> AttachmentDeclaration {
        AttachmentDeclaration {
            name: self.name.clone(),
            kind: IMAGE,
        }
    }
}

#[derive(Debug)]
pub struct BadReference {
    reference: String,
    problem: Problem,
}

#[derive(Debug)]
enum Problem {
    Missing(PathBuf),
    Unreadable(PathBuf, io::Error),
    Unusable(UnusableAttachment),
    TooLarge { request_bytes: usize },
}

impl fmt::Display for BadReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reference = &self.reference;
        match &self.problem {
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

pub fn read_local_images(
    doc_dir: &Path,
    references: Vec<String>,
) -> Result<Vec<LocalImage>, Vec<BadReference>> {
    let mut images = Vec::new();
    let mut bad = Vec::new();
    for reference in references {
        match read_local_image(doc_dir, &reference) {
            Ok(data) => images.push(LocalImage {
                name: reference,
                data,
            }),
            Err(problem) => bad.push(BadReference { reference, problem }),
        }
    }
    if bad.is_empty() { Ok(images) } else { Err(bad) }
}

fn read_local_image(doc_dir: &Path, reference: &str) -> Result<AttachmentData, Problem> {
    let path = resolve(doc_dir, reference);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(Problem::Missing(path));
        }
        Err(error) => return Err(Problem::Unreadable(path, error)),
    };
    AttachmentDetails::inspect(IMAGE, &bytes).map_err(Problem::Unusable)?;
    let data = AttachmentData::new(bytes);
    let request_bytes = attach_request_bytes(reference, &data);
    if request_bytes > MAX_REQUEST_BYTES {
        return Err(Problem::TooLarge { request_bytes });
    }
    Ok(data)
}

fn resolve(doc_dir: &Path, reference: &str) -> PathBuf {
    let decoded = percent_decode(reference);
    let path = Path::new(OsStr::from_bytes(&decoded));
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        doc_dir.join(path)
    }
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
            resolve(doc_dir, "shots/a%20b.png"),
            Path::new("/repo/docs/shots/a b.png")
        );
        assert_eq!(
            resolve(doc_dir, "../c.png"),
            Path::new("/repo/docs/../c.png")
        );
        assert_eq!(resolve(doc_dir, "/tmp/d.png"), Path::new("/tmp/d.png"));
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
