use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::path::Path;

use obelus_protocol::AttachmentDetails;
use serde::{Deserialize, Serialize};

use super::session_dir::{ATTACHMENTS_DIR_NAME, SessionDir};
use super::versioned_record::VersionedRecord;

const ATTACHMENT_MANIFEST_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredAttachment {
    pub details: AttachmentDetails,
    pub file: usize,
}

#[derive(Debug, thiserror::Error)]
#[error("attachment {name:?} names {file:?}, which is not a file under {ATTACHMENTS_DIR_NAME}/")]
pub struct MisplacedAttachmentFile {
    name: String,
    file: String,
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

impl VersionedRecord for AttachmentManifest {
    const NAME: &'static str = "attachment manifest";
    const READABLE_FORMAT_VERSIONS: &'static [u32] = &[ATTACHMENT_MANIFEST_FORMAT_VERSION];
}

impl AttachmentManifest {
    pub fn into_attachments(
        self,
    ) -> Result<BTreeMap<String, StoredAttachment>, MisplacedAttachmentFile> {
        self.attachments
            .into_iter()
            .map(|(name, record)| {
                let Some(file) = file_index(&record.file) else {
                    return Err(MisplacedAttachmentFile {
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
    (SessionDir::relative_attachment(index) == Path::new(file)).then_some(index)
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
                        file: SessionDir::relative_attachment(stored.file)
                            .to_string_lossy()
                            .into_owned(),
                    };
                    (name.clone(), record)
                })
                .collect(),
        }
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
    use crate::store::versioned_record::UnreadableRecord;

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
            AttachmentManifest::from_json(&json)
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
            AttachmentManifest::from_json(json),
            Err(UnreadableRecord::UnknownFormatVersion { version: 2, .. })
        ));
    }

    #[test]
    fn an_image_without_area_is_unreadable() {
        let json = br#"{"format_version": 1, "attachments": {"a.png": {"kind": "image", "file": "attachments/0", "width": 0, "height": 1}}}"#;

        assert!(matches!(
            AttachmentManifest::from_json(json),
            Err(UnreadableRecord::Malformed { .. })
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

            let manifest = AttachmentManifest::from_json(&json).unwrap();

            assert!(
                matches!(
                    manifest.into_attachments(),
                    Err(MisplacedAttachmentFile { .. })
                ),
                "{file}"
            );
        }
    }
}
