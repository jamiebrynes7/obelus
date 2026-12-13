use std::fmt;
use std::num::NonZeroU32;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use imagesize::ImageType;
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentKind {
    Image,
}

impl fmt::Display for AttachmentKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Image => formatter.write_str("image"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentDeclaration {
    pub name: String,
    pub kind: AttachmentKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AttachmentDetails {
    Image {
        width: NonZeroU32,
        height: NonZeroU32,
    },
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum UnusableAttachment {
    #[error("unsupported format: expected a PNG, JPEG, GIF or WebP image")]
    UnsupportedFormat,
    #[error("corrupt image: {0}")]
    Corrupt(String),
    #[error("image without area: {width}x{height} pixels")]
    WithoutArea { width: u32, height: u32 },
}

impl AttachmentDetails {
    pub fn inspect(kind: AttachmentKind, bytes: &[u8]) -> Result<Self, UnusableAttachment> {
        match kind {
            AttachmentKind::Image => inspect_image(bytes),
        }
    }

    pub fn kind(&self) -> AttachmentKind {
        match self {
            Self::Image { .. } => AttachmentKind::Image,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageEncoding {
    Png,
    Jpeg,
    Gif,
    Webp,
}

impl ImageEncoding {
    pub fn of(bytes: &[u8]) -> Result<Self, UnusableAttachment> {
        match imagesize::image_type(bytes) {
            Ok(ImageType::Png) => Ok(Self::Png),
            Ok(ImageType::Jpeg) => Ok(Self::Jpeg),
            Ok(ImageType::Gif) => Ok(Self::Gif),
            Ok(ImageType::Webp) => Ok(Self::Webp),
            Ok(_) | Err(_) => Err(UnusableAttachment::UnsupportedFormat),
        }
    }
}

fn inspect_image(bytes: &[u8]) -> Result<AttachmentDetails, UnusableAttachment> {
    ImageEncoding::of(bytes)?;
    let size = imagesize::blob_size(bytes)
        .map_err(|error| UnusableAttachment::Corrupt(error.to_string()))?;
    let dimension = |pixels: usize| {
        u32::try_from(pixels).map_err(|_| {
            UnusableAttachment::Corrupt(format!("a dimension of {pixels} pixels is too large"))
        })
    };
    let (width, height) = (dimension(size.width)?, dimension(size.height)?);
    let (Some(width), Some(height)) = (NonZeroU32::new(width), NonZeroU32::new(height)) else {
        return Err(UnusableAttachment::WithoutArea { width, height });
    };
    Ok(AttachmentDetails::Image { width, height })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    pub name: String,
    #[serde(flatten)]
    pub details: AttachmentDetails,
}

#[derive(Clone, PartialEq, Eq)]
pub struct AttachmentData(Vec<u8>);

impl AttachmentData {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

impl fmt::Debug for AttachmentData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AttachmentData({} bytes)", self.0.len())
    }
}

impl Serialize for AttachmentData {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&STANDARD.encode(&self.0))
    }
}

impl<'de> Deserialize<'de> for AttachmentData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(Base64Visitor)
    }
}

struct Base64Visitor;

impl Visitor<'_> for Base64Visitor {
    type Value = AttachmentData;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("base64-encoded bytes")
    }

    fn visit_str<E: de::Error>(self, encoded: &str) -> Result<Self::Value, E> {
        STANDARD
            .decode(encoded)
            .map(AttachmentData)
            .map_err(|error| E::custom(format!("invalid base64: {error}")))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::test_support::{gif_header, image_details, jpeg_header, png_header, webp_header};

    #[test]
    fn an_attachment_kind_reads_as_its_wire_name() {
        let kind = AttachmentKind::Image;

        assert_eq!(json!(kind.to_string()), serde_json::to_value(kind).unwrap());
    }

    #[test]
    fn a_declaration_names_the_attachment_and_its_kind() {
        let declaration = AttachmentDeclaration {
            name: "shots/queue.png".to_owned(),
            kind: AttachmentKind::Image,
        };

        let json = serde_json::to_value(&declaration).unwrap();

        assert_eq!(json, json!({"name": "shots/queue.png", "kind": "image"}));
        assert_eq!(
            serde_json::from_value::<AttachmentDeclaration>(json).unwrap(),
            declaration
        );
    }

    #[test]
    fn an_attachment_lists_its_name_kind_and_dimensions() {
        let attachment = Attachment {
            name: "shots/queue.png".to_owned(),
            details: image_details(640, 480),
        };

        let json = serde_json::to_value(&attachment).unwrap();

        assert_eq!(
            json,
            json!({"name": "shots/queue.png", "kind": "image", "width": 640, "height": 480})
        );
        assert_eq!(
            serde_json::from_value::<Attachment>(json).unwrap(),
            attachment
        );
    }

    #[test]
    fn an_unknown_kind_is_rejected_on_the_wire() {
        assert!(
            serde_json::from_value::<AttachmentDeclaration>(json!({"name": "a", "kind": "video"}))
                .is_err()
        );
    }

    #[test]
    fn data_travels_as_standard_base64_and_roundtrips_every_byte() {
        let bytes: Vec<u8> = (0..=255).collect();
        let data = AttachmentData::new(bytes.clone());

        let json = serde_json::to_value(&data).unwrap();

        assert_eq!(json, json!(STANDARD.encode(&bytes)));
        assert_eq!(
            serde_json::from_value::<AttachmentData>(json)
                .unwrap()
                .into_bytes(),
            bytes
        );
    }

    #[test]
    fn data_that_is_not_base64_is_rejected() {
        let error = serde_json::from_value::<AttachmentData>(json!("not base64!")).unwrap_err();

        assert!(error.to_string().contains("invalid base64"), "{error}");
    }

    #[test]
    fn each_supported_image_format_is_read_for_its_dimensions() {
        for (format, header) in [
            ("png", png_header(640, 480)),
            ("jpeg", jpeg_header(640, 480)),
            ("gif", gif_header(640, 480)),
            ("webp", webp_header(640, 480)),
        ] {
            assert_eq!(
                AttachmentDetails::inspect(AttachmentKind::Image, &header),
                Ok(image_details(640, 480)),
                "{format}"
            );
        }
    }

    #[test]
    fn each_supported_image_format_is_recognised_by_its_encoding() {
        assert_eq!(ImageEncoding::of(&png_header(1, 1)), Ok(ImageEncoding::Png));
        assert_eq!(
            ImageEncoding::of(&jpeg_header(1, 1)),
            Ok(ImageEncoding::Jpeg)
        );
        assert_eq!(ImageEncoding::of(&gif_header(1, 1)), Ok(ImageEncoding::Gif));
        assert_eq!(
            ImageEncoding::of(&webp_header(1, 1)),
            Ok(ImageEncoding::Webp)
        );
    }

    #[test]
    fn svg_and_other_formats_are_unsupported() {
        for bytes in [
            &br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#[..],
            b"BM\x3a\0\0\0\0\0\0\0\x36\0\0\0\x28\0\0\0\x01\0\0\0\x01\0\0\0",
            b"plain text",
            b"",
        ] {
            assert_eq!(
                AttachmentDetails::inspect(AttachmentKind::Image, bytes),
                Err(UnusableAttachment::UnsupportedFormat),
                "{bytes:?}"
            );
        }
    }

    #[test]
    fn an_image_without_area_is_unusable() {
        for (header, width, height) in [
            (png_header(0, 480), 0, 480),
            (png_header(640, 0), 640, 0),
            (jpeg_header(0, 480), 0, 480),
            (gif_header(640, 0), 640, 0),
        ] {
            assert_eq!(
                AttachmentDetails::inspect(AttachmentKind::Image, &header),
                Err(UnusableAttachment::WithoutArea { width, height }),
                "{width}x{height}"
            );
        }
    }

    #[test]
    fn an_attachment_without_area_is_rejected_on_the_wire() {
        for (width, height) in [(0, 480), (640, 0)] {
            assert!(
                serde_json::from_value::<Attachment>(
                    json!({"name": "a.png", "kind": "image", "width": width, "height": height})
                )
                .is_err(),
                "{width}x{height}"
            );
        }
    }

    #[test]
    fn a_truncated_image_is_corrupt() {
        let truncated = &png_header(640, 480)[..12];

        assert!(matches!(
            AttachmentDetails::inspect(AttachmentKind::Image, truncated),
            Err(UnusableAttachment::Corrupt(_))
        ));
    }
}
