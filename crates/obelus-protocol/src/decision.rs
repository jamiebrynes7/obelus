use std::ops::RangeInclusive;
use std::path::PathBuf;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::attachment::AttachmentDetails;
use crate::image_region::{ImageRegion, InvalidPixelRegion, PixelRegion};
use crate::session::Subject;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Approved,
    ChangesRequested,
    Dismissed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "[u32; 2]", into = "[u32; 2]")]
pub struct LineRange {
    first: u32,
    last: u32,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "invalid line range [{first}, {last}]: lines start at 1 and the first must not follow the last"
)]
pub struct InvalidLineRange {
    first: u32,
    last: u32,
}

impl TryFrom<[u32; 2]> for LineRange {
    type Error = InvalidLineRange;

    fn try_from([first, last]: [u32; 2]) -> Result<Self, Self::Error> {
        if first == 0 || first > last {
            Err(InvalidLineRange { first, last })
        } else {
            Ok(Self { first, last })
        }
    }
}

impl From<LineRange> for [u32; 2] {
    fn from(range: LineRange) -> Self {
        [range.first, range.last]
    }
}

impl From<LineRange> for RangeInclusive<usize> {
    fn from(range: LineRange) -> Self {
        range.first as usize..=range.last as usize
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileLines {
    pub file: PathBuf,
    pub lines: LineRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnRange {
    first: u32,
    last: u32,
}

impl From<ColumnRange> for [u32; 2] {
    fn from(range: ColumnRange) -> Self {
        [range.first, range.last]
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "invalid columns [{first}, {last}]: columns start at 1, and within one line the first must not follow the last"
)]
pub struct InvalidColumnRange {
    first: u32,
    last: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileSpan {
    lines: FileLines,
    narrowing: Option<Narrowing>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Narrowing {
    Columns(ColumnRange),
    ImageRegion(ImageRegion),
}

impl FileSpan {
    pub fn narrowed_to_columns(
        lines: FileLines,
        [first, last]: [u32; 2],
    ) -> Result<Self, InvalidColumnRange> {
        let [first_line, last_line] = <[u32; 2]>::from(lines.lines);
        let runs_backwards = first_line == last_line && first > last;
        if first == 0 || last == 0 || runs_backwards {
            return Err(InvalidColumnRange { first, last });
        }
        Ok(Self {
            lines,
            narrowing: Some(Narrowing::Columns(ColumnRange { first, last })),
        })
    }

    pub fn narrowed_to_image_region(lines: FileLines, region: ImageRegion) -> Self {
        Self {
            lines,
            narrowing: Some(Narrowing::ImageRegion(region)),
        }
    }

    pub fn lines(&self) -> &FileLines {
        &self.lines
    }

    pub fn columns(&self) -> Option<ColumnRange> {
        match &self.narrowing {
            Some(Narrowing::Columns(columns)) => Some(*columns),
            Some(Narrowing::ImageRegion(_)) | None => None,
        }
    }

    pub fn image_region(&self) -> Option<&ImageRegion> {
        match &self.narrowing {
            Some(Narrowing::ImageRegion(region)) => Some(region),
            Some(Narrowing::Columns(_)) | None => None,
        }
    }
}

impl From<FileLines> for FileSpan {
    fn from(lines: FileLines) -> Self {
        Self {
            lines,
            narrowing: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffLines {
    Old(FileLines),
    New(FileLines),
    OldAndNew { old: FileLines, new: FileLines },
}

impl DiffLines {
    pub fn old_lines(&self) -> Option<&FileLines> {
        match self {
            Self::Old(old) | Self::OldAndNew { old, .. } => Some(old),
            Self::New(_) => None,
        }
    }

    pub fn new_lines(&self) -> Option<&FileLines> {
        match self {
            Self::New(new) | Self::OldAndNew { new, .. } => Some(new),
            Self::Old(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "AnchorFields", into = "AnchorFields")]
pub enum Anchor {
    File(FileSpan),
    Diff(DiffLines),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MisfittingAnchor {
    #[error("an annotation on a review must anchor `old`, `new` or both")]
    ReviewNeedsDiffLines,
    #[error("an annotation on an annotate session must anchor `file` and `lines`")]
    AnnotateNeedsFileLines,
    #[error("an annotation's `image` is not one of the session's attachments")]
    UnknownImage,
    #[error("an annotation's `region` extends past its image")]
    RegionOutsideImage,
}

impl Anchor {
    pub fn fit(
        &self,
        subject: &Subject,
        attachment: impl Fn(&str) -> Option<AttachmentDetails>,
    ) -> Result<(), MisfittingAnchor> {
        match (self, subject) {
            (Self::File(span), Subject::Annotate { .. }) => {
                let Some(ImageRegion { image, region }) = span.image_region() else {
                    return Ok(());
                };
                let details = attachment(image).ok_or(MisfittingAnchor::UnknownImage)?;
                if region.fits_within(details) {
                    Ok(())
                } else {
                    Err(MisfittingAnchor::RegionOutsideImage)
                }
            }
            (Self::Diff(_), Subject::Review) => Ok(()),
            (Self::File(_), Subject::Review) => Err(MisfittingAnchor::ReviewNeedsDiffLines),
            (Self::Diff(_), Subject::Annotate { .. }) => {
                Err(MisfittingAnchor::AnnotateNeedsFileLines)
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
struct AnchorFields {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    file: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lines: Option<LineRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    columns: Option<[u32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    region: Option<[u32; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    old: Option<FileLines>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    new: Option<FileLines>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum InvalidAnchor {
    #[error("an annotation anchors either `file` and `lines` or `old` and `new`, not both")]
    Mixed,
    #[error("an annotation needs `file` and `lines`, or `old`, `new` or both")]
    Missing,
    #[error(transparent)]
    Columns(#[from] InvalidColumnRange),
    #[error("an annotation's `image` and `region` come together or not at all")]
    HalfAnImageRegion,
    #[error("an annotation narrows its lines to `columns` or to an image `region`, not both")]
    ColumnsAndImageRegion,
    #[error(transparent)]
    Region(#[from] InvalidPixelRegion),
}

impl TryFrom<AnchorFields> for Anchor {
    type Error = InvalidAnchor;

    fn try_from(fields: AnchorFields) -> Result<Self, Self::Error> {
        let image_region = match (fields.image, fields.region) {
            (Some(image), Some(region)) => Some(ImageRegion {
                image,
                region: PixelRegion::try_from(region)?,
            }),
            (None, None) => None,
            _ => return Err(InvalidAnchor::HalfAnImageRegion),
        };
        let file_span = match (fields.file, fields.lines, fields.columns, image_region) {
            (_, _, Some(_), Some(_)) => return Err(InvalidAnchor::ColumnsAndImageRegion),
            (Some(file), Some(lines), None, None) => {
                Some(FileSpan::from(FileLines { file, lines }))
            }
            (Some(file), Some(lines), Some(columns), None) => Some(FileSpan::narrowed_to_columns(
                FileLines { file, lines },
                columns,
            )?),
            (Some(file), Some(lines), None, Some(region)) => Some(
                FileSpan::narrowed_to_image_region(FileLines { file, lines }, region),
            ),
            (None, None, None, None) => None,
            _ => return Err(InvalidAnchor::Missing),
        };
        match (file_span, fields.old, fields.new) {
            (Some(span), None, None) => Ok(Self::File(span)),
            (Some(_), _, _) => Err(InvalidAnchor::Mixed),
            (None, Some(old), Some(new)) => Ok(Self::Diff(DiffLines::OldAndNew { old, new })),
            (None, Some(old), None) => Ok(Self::Diff(DiffLines::Old(old))),
            (None, None, Some(new)) => Ok(Self::Diff(DiffLines::New(new))),
            (None, None, None) => Err(InvalidAnchor::Missing),
        }
    }
}

impl From<Anchor> for AnchorFields {
    fn from(anchor: Anchor) -> Self {
        let none = Self {
            file: None,
            lines: None,
            columns: None,
            image: None,
            region: None,
            old: None,
            new: None,
        };
        match anchor {
            Anchor::File(FileSpan {
                lines: FileLines { file, lines },
                narrowing,
            }) => {
                let file_lines = Self {
                    file: Some(file),
                    lines: Some(lines),
                    ..none
                };
                match narrowing {
                    None => file_lines,
                    Some(Narrowing::Columns(columns)) => Self {
                        columns: Some(columns.into()),
                        ..file_lines
                    },
                    Some(Narrowing::ImageRegion(ImageRegion { image, region })) => Self {
                        image: Some(image),
                        region: Some(region.into()),
                        ..file_lines
                    },
                }
            }
            Anchor::Diff(DiffLines::Old(old)) => Self {
                old: Some(old),
                ..none
            },
            Anchor::Diff(DiffLines::New(new)) => Self {
                new: Some(new),
                ..none
            },
            Anchor::Diff(DiffLines::OldAndNew { old, new }) => Self {
                old: Some(old),
                new: Some(new),
                ..none
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Annotation {
    #[serde(flatten)]
    pub anchor: Anchor,
    pub quote: String,
    pub comment: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ruling {
    #[serde(rename = "decision")]
    pub verdict: Verdict,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    #[serde(default)]
    pub annotations: Vec<Annotation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    #[serde(flatten)]
    pub ruling: Ruling,
    pub decided_at: Timestamp,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::test_support::{annotate_decision, file_lines, image_details, review_decision};

    fn no_attachments(_: &str) -> Option<AttachmentDetails> {
        None
    }

    fn region_anchor(image: &str, region: [u32; 4]) -> Anchor {
        Anchor::File(FileSpan::narrowed_to_image_region(
            file_lines("/repo/doc.md", 12, 12),
            ImageRegion {
                image: image.to_owned(),
                region: PixelRegion::try_from(region).unwrap(),
            },
        ))
    }

    #[test]
    fn an_annotate_anchor_may_narrow_its_lines_to_a_region_of_an_image() {
        let json = json!({
            "file": "/repo/doc.md",
            "lines": [12, 12],
            "image": "shots/queue.png",
            "region": [40, 120, 300, 80],
        });
        let anchor = region_anchor("shots/queue.png", [40, 120, 300, 80]);

        assert_eq!(serde_json::to_value(&anchor).unwrap(), json);
        assert_eq!(serde_json::from_value::<Anchor>(json).unwrap(), anchor);
    }

    #[test]
    fn an_image_region_needs_both_halves_file_lines_no_columns_and_area() {
        for (anchor, rejection) in [
            (
                json!({"file": "/repo/doc.md", "lines": [1, 1], "image": "a.png"}),
                InvalidAnchor::HalfAnImageRegion.to_string(),
            ),
            (
                json!({"file": "/repo/doc.md", "lines": [1, 1], "region": [0, 0, 1, 1]}),
                InvalidAnchor::HalfAnImageRegion.to_string(),
            ),
            (
                json!({"image": "a.png", "region": [0, 0, 1, 1]}),
                InvalidAnchor::Missing.to_string(),
            ),
            (
                json!({"file": "/repo/doc.md", "image": "a.png", "region": [0, 0, 1, 1]}),
                InvalidAnchor::Missing.to_string(),
            ),
            (
                json!({
                    "file": "/repo/doc.md", "lines": [1, 1], "columns": [1, 2],
                    "image": "a.png", "region": [0, 0, 1, 1],
                }),
                InvalidAnchor::ColumnsAndImageRegion.to_string(),
            ),
            (
                json!({"file": "/repo/doc.md", "lines": [1, 1], "image": "a.png", "region": [0, 0, 0, 4]}),
                "width and height are at least 1".to_owned(),
            ),
        ] {
            let error = serde_json::from_value::<Anchor>(anchor.clone()).unwrap_err();

            assert!(error.to_string().contains(&rejection), "{anchor}: {error}");
        }
    }

    #[test]
    fn an_image_region_fits_only_an_attached_image_it_stays_within() {
        let annotate = Subject::Annotate {
            path: PathBuf::from("/repo/doc.md"),
        };
        let attached = |name: &str| (name == "shots/queue.png").then_some(image_details(640, 480));

        assert_eq!(
            region_anchor("shots/queue.png", [600, 0, 40, 480]).fit(&annotate, attached),
            Ok(())
        );
        assert_eq!(
            region_anchor("shots/other.png", [0, 0, 1, 1]).fit(&annotate, attached),
            Err(MisfittingAnchor::UnknownImage)
        );
        assert_eq!(
            region_anchor("shots/queue.png", [600, 0, 41, 1]).fit(&annotate, attached),
            Err(MisfittingAnchor::RegionOutsideImage)
        );
        assert_eq!(
            region_anchor("shots/queue.png", [0, 0, 1, 1]).fit(&Subject::Review, attached),
            Err(MisfittingAnchor::ReviewNeedsDiffLines)
        );
    }

    #[test]
    fn a_file_anchor_fits_only_an_annotate_session_and_a_diff_anchor_only_a_review() {
        let file = Anchor::File(file_lines("/repo/doc.md", 3, 3).into());
        let diff = Anchor::Diff(DiffLines::New(file_lines("src/lib.rs", 1, 2)));
        let annotate = Subject::Annotate {
            path: PathBuf::from("/repo/doc.md"),
        };

        assert_eq!(
            [
                file.fit(&annotate, no_attachments),
                diff.fit(&Subject::Review, no_attachments),
                file.fit(&Subject::Review, no_attachments),
                diff.fit(&annotate, no_attachments),
            ],
            [
                Ok(()),
                Ok(()),
                Err(MisfittingAnchor::ReviewNeedsDiffLines),
                Err(MisfittingAnchor::AnnotateNeedsFileLines),
            ]
        );
    }

    #[test]
    fn a_review_decision_has_the_spec_wire_shape() {
        let decision = review_decision("2026-11-29T12:00:00Z");

        let json = serde_json::to_value(&decision).unwrap();

        assert_eq!(
            json,
            json!({
                "decision": "changes_requested",
                "decided_at": "2026-11-29T12:00:00Z",
                "comment": "close, but not yet",
                "annotations": [{
                    "old": {"file": "src/lib.rs", "lines": [10, 11]},
                    "new": {"file": "src/lib.rs", "lines": [12, 18]},
                    "quote": "fn main() {}",
                    "comment": "what to change",
                }],
            })
        );
        assert_eq!(serde_json::from_value::<Decision>(json).unwrap(), decision);
    }

    #[test]
    fn an_annotate_decision_anchors_a_file_and_omits_an_absent_comment() {
        let decision = annotate_decision("2026-11-29T12:00:00Z");

        let json = serde_json::to_value(&decision).unwrap();

        assert_eq!(
            json,
            json!({
                "decision": "approved",
                "decided_at": "2026-11-29T12:00:00Z",
                "annotations": [{
                    "file": "/repo/doc.md",
                    "lines": [3, 3],
                    "quote": "Some prose.",
                    "comment": "a nit",
                }],
            })
        );
        assert_eq!(serde_json::from_value::<Decision>(json).unwrap(), decision);
    }

    #[test]
    fn an_annotate_anchor_may_narrow_its_lines_to_columns() {
        let json = json!({"file": "/repo/doc.md", "lines": [9, 9], "columns": [10, 14]});
        let anchor = Anchor::File(
            FileSpan::narrowed_to_columns(file_lines("/repo/doc.md", 9, 9), [10, 14]).unwrap(),
        );

        assert_eq!(serde_json::to_value(&anchor).unwrap(), json);
        assert_eq!(serde_json::from_value::<Anchor>(json).unwrap(), anchor);
    }

    #[test]
    fn columns_start_at_one_and_run_forwards_within_one_line() {
        let narrowed = |first_line, last_line, columns| {
            FileSpan::narrowed_to_columns(
                file_lines("/repo/doc.md", first_line, last_line),
                columns,
            )
            .map(|span| span.columns().map(<[u32; 2]>::from))
        };

        assert_eq!(narrowed(4, 4, [3, 3]), Ok(Some([3, 3])));
        assert_eq!(narrowed(4, 6, [9, 2]), Ok(Some([9, 2])));
        assert_eq!(
            narrowed(4, 4, [5, 4]),
            Err(InvalidColumnRange { first: 5, last: 4 })
        );
        assert_eq!(
            narrowed(4, 6, [0, 2]),
            Err(InvalidColumnRange { first: 0, last: 2 })
        );
        assert_eq!(
            narrowed(4, 6, [2, 0]),
            Err(InvalidColumnRange { first: 2, last: 0 })
        );
    }

    #[test]
    fn columns_without_file_lines_or_beside_diff_lines_are_rejected() {
        for (anchor, rejection) in [
            (json!({"columns": [1, 2]}), InvalidAnchor::Missing),
            (
                json!({"file": "/repo/doc.md", "columns": [1, 2]}),
                InvalidAnchor::Missing,
            ),
            (
                json!({"new": {"file": "src/lib.rs", "lines": [1, 1]}, "columns": [1, 2]}),
                InvalidAnchor::Missing,
            ),
            (
                json!({"file": "/repo/doc.md", "lines": [2, 2], "columns": [3, 1]}),
                InvalidAnchor::Columns(InvalidColumnRange { first: 3, last: 1 }),
            ),
        ] {
            let error = serde_json::from_value::<Anchor>(anchor).unwrap_err();

            assert!(
                error.to_string().contains(&rejection.to_string()),
                "{error}"
            );
        }
    }

    #[test]
    fn a_review_annotation_may_anchor_one_side_alone() {
        for (side, lines) in [
            ("old", DiffLines::Old(file_lines("src/lib.rs", 4, 4))),
            ("new", DiffLines::New(file_lines("src/lib.rs", 4, 4))),
        ] {
            let json = json!({side: {"file": "src/lib.rs", "lines": [4, 4]}});

            assert_eq!(
                serde_json::to_value(Anchor::Diff(lines.clone())).unwrap(),
                json
            );
            assert_eq!(
                serde_json::from_value::<Anchor>(json).unwrap(),
                Anchor::Diff(lines)
            );
        }
    }

    #[test]
    fn an_anchor_mixing_file_lines_with_diff_lines_is_rejected() {
        let error = serde_json::from_value::<Annotation>(json!({
            "file": "src/lib.rs",
            "lines": [1, 2],
            "old": {"file": "src/lib.rs", "lines": [1, 2]},
            "quote": "a",
            "comment": "b",
        }))
        .unwrap_err();

        assert!(
            error
                .to_string()
                .contains(&InvalidAnchor::Mixed.to_string()),
            "{error}"
        );
    }

    #[test]
    fn an_anchor_without_lines_is_rejected() {
        for anchor in [
            json!({}),
            json!({"file": "src/lib.rs"}),
            json!({"lines": [1, 2]}),
            json!({"file": "src/lib.rs", "side": "new"}),
        ] {
            let error = serde_json::from_value::<Anchor>(anchor).unwrap_err();

            assert!(
                error
                    .to_string()
                    .contains(&InvalidAnchor::Missing.to_string()),
                "{error}"
            );
        }
    }

    #[test]
    fn a_new_decision_may_omit_its_comment_and_annotations() {
        let ruling: Ruling = serde_json::from_value(json!({"decision": "dismissed"})).unwrap();

        assert_eq!(
            ruling,
            Ruling {
                verdict: Verdict::Dismissed,
                comment: None,
                annotations: vec![],
            }
        );
    }

    #[test]
    fn a_line_range_starts_at_one_and_never_runs_backwards() {
        assert!(LineRange::try_from([1, 1]).is_ok());
        assert!(LineRange::try_from([12, 18]).is_ok());
        assert_eq!(
            LineRange::try_from([0, 3]),
            Err(InvalidLineRange { first: 0, last: 3 })
        );
        assert_eq!(
            LineRange::try_from([5, 4]),
            Err(InvalidLineRange { first: 5, last: 4 })
        );
        assert!(serde_json::from_value::<LineRange>(json!([5, 4])).is_err());
    }

    #[test]
    fn a_line_range_spans_its_first_to_its_last_line_inclusive() {
        let range = LineRange::try_from([12, 18]).unwrap();

        assert_eq!(RangeInclusive::<usize>::from(range), 12..=18);
    }
}
