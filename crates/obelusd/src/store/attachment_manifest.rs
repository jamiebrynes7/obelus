use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use obelus_protocol::AttachmentDetails;
use serde::{Deserialize, Serialize};

const ATTACHMENT_MANIFEST_FORMAT_VERSION: u32 = 1;
pub const ATTACHMENTS_DIR_NAME: &str = "attachments";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredAttachment {
    pub details: AttachmentDetails,
    pub file: usize,
}

impl StoredAttachment {
    pub fn relative_path(&self) -> PathBuf {
        attachment_file(self.file)
    }
}

pub fn attachment_file(index: usize) -> PathBuf {
    Path::new(ATTACHMENTS_DIR_NAME).join(index.to_string())
}

#[derive(Debug, thiserror::Error)]
pub enum UnreadableAttachmentManifest {
    #[error("malformed attachment manifest: {0}")]
    Malformed(#[from] serde_json::Error),
    #[error("unknown attachment manifest format version {0}")]
    UnknownFormatVersion(u32),
    #[error(
        "attachment {name:?} names {file:?}, which is not a file under {ATTACHMENTS_DIR_NAME}/"
    )]
    MisplacedFile { name: String, file: String },
}

#[derive(Deserialize)]
struct FormatVersion {
    format_version: u32,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct AttachmentManifest {
    format_version: u32,
    attachments: BTreeMap<String, AttachmentRecord>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct AttachmentRecord {
    #[serde(flatten)]
    details: AttachmentDetailsRecord,
    file: String,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum AttachmentDetailsRecord {
    Image {
        width: NonZeroU32,
        height: NonZeroU32,
    },
}

impl AttachmentManifest {
    pub fn to_json(&self) -> serde_json::Result<Vec<u8>> {
        serde_json::to_vec_pretty(self)
    }

    pub fn into_attachments(
        self,
    ) -> Result<BTreeMap<String, StoredAttachment>, UnreadableAttachmentManifest> {
        self.attachments
            .into_iter()
            .map(|(name, record)| {
                let Some(file) = file_index(&record.file) else {
                    return Err(UnreadableAttachmentManifest::MisplacedFile {
                        name,
                        file: record.file,
                    });
                };
                let details = AttachmentDetails::from(record.details);
                Ok((name, StoredAttachment { details, file }))
            })
            .collect()
    }
}

fn file_index(file: &str) -> Option<usize> {
    let index = file
        .strip_prefix(ATTACHMENTS_DIR_NAME)?
        .strip_prefix('/')?
        .parse()
        .ok()?;
    (attachment_file(index) == Path::new(file)).then_some(index)
}

impl<'a> FromIterator<(&'a String, &'a StoredAttachment)> for AttachmentManifest {
    fn from_iter<I: IntoIterator<Item = (&'a String, &'a StoredAttachment)>>(iter: I) -> Self {
        Self {
            format_version: ATTACHMENT_MANIFEST_FORMAT_VERSION,
            attachments: iter
                .into_iter()
                .map(|(name, stored)| {
                    let record = AttachmentRecord {
                        details: AttachmentDetailsRecord::from(stored.details),
                        file: stored.relative_path().to_string_lossy().into_owned(),
                    };
                    (name.clone(), record)
                })
                .collect(),
        }
    }
}

impl TryFrom<&[u8]> for AttachmentManifest {
    type Error = UnreadableAttachmentManifest;

    fn try_from(json: &[u8]) -> Result<Self, Self::Error> {
        let FormatVersion { format_version } = serde_json::from_slice(json)?;
        if format_version != ATTACHMENT_MANIFEST_FORMAT_VERSION {
            return Err(UnreadableAttachmentManifest::UnknownFormatVersion(
                format_version,
            ));
        }
        Ok(serde_json::from_slice(json)?)
    }
}

impl From<AttachmentDetails> for AttachmentDetailsRecord {
    fn from(details: AttachmentDetails) -> Self {
        match details {
            AttachmentDetails::Image { width, height } => Self::Image { width, height },
        }
    }
}

impl From<AttachmentDetailsRecord> for AttachmentDetails {
    fn from(record: AttachmentDetailsRecord) -> Self {
        match record {
            AttachmentDetailsRecord::Image { width, height } => Self::Image { width, height },
        }
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::image_details;
    use serde_json::json;

    use super::*;

    fn image(width: u32, height: u32, file: usize) -> StoredAttachment {
        StoredAttachment {
            details: image_details(width, height),
            file,
        }
    }

    #[test]
    fn a_manifest_maps_each_name_to_its_kind_file_and_dimensions() {
        let attachments = BTreeMap::from([
            ("shots/queue.png".to_owned(), image(640, 480, 0)),
            ("b.gif".to_owned(), image(1, 2, 1)),
        ]);

        let json = AttachmentManifest::from_iter(&attachments)
            .to_json()
            .unwrap();

        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&json).unwrap(),
            json!({
                "format_version": 1,
                "attachments": {
                    "shots/queue.png": {"kind": "image", "file": "attachments/0", "width": 640, "height": 480},
                    "b.gif": {"kind": "image", "file": "attachments/1", "width": 1, "height": 2},
                },
            })
        );
        assert_eq!(
            AttachmentManifest::try_from(json.as_slice())
                .unwrap()
                .into_attachments()
                .unwrap(),
            attachments
        );
    }

    #[test]
    fn an_unknown_format_version_is_unreadable() {
        let json = br#"{"format_version": 2, "attachments": {}}"#;

        assert!(matches!(
            AttachmentManifest::try_from(&json[..]),
            Err(UnreadableAttachmentManifest::UnknownFormatVersion(2))
        ));
    }

    #[test]
    fn an_image_without_area_is_unreadable() {
        let json = br#"{"format_version": 1, "attachments": {"a.png": {"kind": "image", "file": "attachments/0", "width": 0, "height": 1}}}"#;

        assert!(matches!(
            AttachmentManifest::try_from(&json[..]),
            Err(UnreadableAttachmentManifest::Malformed(_))
        ));
    }

    #[test]
    fn a_file_outside_the_attachments_directory_is_refused() {
        for file in [
            "../../etc/passwd",
            "attachments/../x",
            "attachments/+0",
            "content.md",
        ] {
            let json = serde_json::to_vec(&json!({
                "format_version": 1,
                "attachments": {"a.png": {"kind": "image", "file": file, "width": 1, "height": 1}},
            }))
            .unwrap();

            let manifest = AttachmentManifest::try_from(json.as_slice()).unwrap();

            assert!(
                matches!(
                    manifest.into_attachments(),
                    Err(UnreadableAttachmentManifest::MisplacedFile { .. })
                ),
                "{file}"
            );
        }
    }
}
