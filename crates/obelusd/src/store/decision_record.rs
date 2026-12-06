use std::path::PathBuf;

use jiff::Timestamp;
use obelus_protocol::{
    Anchor, Annotation, Decision, DiffLines, FileLines, FileSpan, ImageRegion, InvalidColumnRange,
    InvalidLineRange, InvalidPixelRegion, LineRange, PixelRegion, Ruling, Verdict,
};
use serde::{Deserialize, Serialize};

const DECISION_RECORD_FORMAT_VERSION: u32 = 3;
const READABLE_DECISION_RECORD_FORMAT_VERSIONS: [u32; 2] = [2, DECISION_RECORD_FORMAT_VERSION];

#[derive(Debug, thiserror::Error)]
pub enum UnreadableDecisionRecord {
    #[error("malformed decision record: {0}")]
    Malformed(#[from] serde_json::Error),
    #[error("unknown decision record format version {0}")]
    UnknownFormatVersion(u32),
}

#[derive(Debug, thiserror::Error)]
#[error("decision record has an invalid annotation: {0}")]
pub struct InvalidDecisionRecord(#[from] InvalidAnchorRecord);

#[derive(Debug, thiserror::Error)]
pub enum InvalidAnchorRecord {
    #[error(transparent)]
    Lines(#[from] InvalidLineRange),
    #[error(transparent)]
    Columns(#[from] InvalidColumnRange),
    #[error(transparent)]
    Region(#[from] InvalidPixelRegion),
    #[error("an annotation narrows its lines to both columns and an image region")]
    ColumnsAndImageRegion,
}

#[derive(Deserialize)]
struct FormatVersion {
    format_version: u32,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct DecisionRecord {
    format_version: u32,
    verdict: VerdictRecord,
    decided_at: Timestamp,
    comment: Option<String>,
    annotations: Vec<AnnotationRecord>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum VerdictRecord {
    Approved,
    ChangesRequested,
    Dismissed,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct AnnotationRecord {
    anchor: AnchorRecord,
    quote: String,
    comment: String,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum AnchorRecord {
    File(FileSpanRecord),
    Old(FileLinesRecord),
    New(FileLinesRecord),
    OldAndNew {
        old: FileLinesRecord,
        new: FileLinesRecord,
    },
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct FileSpanRecord {
    #[serde(flatten)]
    lines: FileLinesRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    columns: Option<[u32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    image_region: Option<ImageRegionRecord>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct ImageRegionRecord {
    image: String,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct FileLinesRecord {
    file: PathBuf,
    first_line: u32,
    last_line: u32,
}

impl DecisionRecord {
    pub fn to_json(&self) -> serde_json::Result<Vec<u8>> {
        serde_json::to_vec_pretty(self)
    }
}

impl TryFrom<&[u8]> for DecisionRecord {
    type Error = UnreadableDecisionRecord;

    fn try_from(json: &[u8]) -> Result<Self, Self::Error> {
        let FormatVersion { format_version } = serde_json::from_slice(json)?;
        if !READABLE_DECISION_RECORD_FORMAT_VERSIONS.contains(&format_version) {
            return Err(UnreadableDecisionRecord::UnknownFormatVersion(
                format_version,
            ));
        }
        Ok(serde_json::from_slice(json)?)
    }
}

impl From<&Decision> for DecisionRecord {
    fn from(decision: &Decision) -> Self {
        let ruling = &decision.ruling;
        Self {
            format_version: DECISION_RECORD_FORMAT_VERSION,
            verdict: VerdictRecord::from(ruling.verdict),
            decided_at: decision.decided_at,
            comment: ruling.comment.clone(),
            annotations: ruling
                .annotations
                .iter()
                .map(AnnotationRecord::from)
                .collect(),
        }
    }
}

impl TryFrom<DecisionRecord> for Decision {
    type Error = InvalidDecisionRecord;

    fn try_from(record: DecisionRecord) -> Result<Self, Self::Error> {
        Ok(Self {
            ruling: Ruling {
                verdict: record.verdict.into(),
                comment: record.comment,
                annotations: record
                    .annotations
                    .into_iter()
                    .map(Annotation::try_from)
                    .collect::<Result<_, _>>()?,
            },
            decided_at: record.decided_at,
        })
    }
}

impl From<&Annotation> for AnnotationRecord {
    fn from(annotation: &Annotation) -> Self {
        Self {
            anchor: AnchorRecord::from(&annotation.anchor),
            quote: annotation.quote.clone(),
            comment: annotation.comment.clone(),
        }
    }
}

impl TryFrom<AnnotationRecord> for Annotation {
    type Error = InvalidAnchorRecord;

    fn try_from(record: AnnotationRecord) -> Result<Self, Self::Error> {
        Ok(Self {
            anchor: Anchor::try_from(record.anchor)?,
            quote: record.quote,
            comment: record.comment,
        })
    }
}

impl From<&Anchor> for AnchorRecord {
    fn from(anchor: &Anchor) -> Self {
        match anchor {
            Anchor::File(span) => Self::File(FileSpanRecord {
                lines: span.lines().into(),
                columns: span.columns().map(<[u32; 2]>::from),
                image_region: span.image_region().map(ImageRegionRecord::from),
            }),
            Anchor::Diff(DiffLines::Old(old)) => Self::Old(old.into()),
            Anchor::Diff(DiffLines::New(new)) => Self::New(new.into()),
            Anchor::Diff(DiffLines::OldAndNew { old, new }) => Self::OldAndNew {
                old: old.into(),
                new: new.into(),
            },
        }
    }
}

impl TryFrom<AnchorRecord> for Anchor {
    type Error = InvalidAnchorRecord;

    fn try_from(record: AnchorRecord) -> Result<Self, Self::Error> {
        Ok(match record {
            AnchorRecord::File(span) => Self::File(span.try_into()?),
            AnchorRecord::Old(old) => Self::Diff(DiffLines::Old(old.try_into()?)),
            AnchorRecord::New(new) => Self::Diff(DiffLines::New(new.try_into()?)),
            AnchorRecord::OldAndNew { old, new } => Self::Diff(DiffLines::OldAndNew {
                old: old.try_into()?,
                new: new.try_into()?,
            }),
        })
    }
}

impl From<&FileLines> for FileLinesRecord {
    fn from(lines: &FileLines) -> Self {
        let [first_line, last_line] = <[u32; 2]>::from(lines.lines);
        Self {
            file: lines.file.clone(),
            first_line,
            last_line,
        }
    }
}

impl TryFrom<FileLinesRecord> for FileLines {
    type Error = InvalidLineRange;

    fn try_from(record: FileLinesRecord) -> Result<Self, Self::Error> {
        Ok(Self {
            file: record.file,
            lines: LineRange::try_from([record.first_line, record.last_line])?,
        })
    }
}

impl TryFrom<FileSpanRecord> for FileSpan {
    type Error = InvalidAnchorRecord;

    fn try_from(record: FileSpanRecord) -> Result<Self, Self::Error> {
        let lines = FileLines::try_from(record.lines)?;
        Ok(match (record.columns, record.image_region) {
            (None, None) => Self::from(lines),
            (Some(columns), None) => Self::narrowed_to_columns(lines, columns)?,
            (None, Some(region)) => Self::narrowed_to_image_region(lines, region.try_into()?),
            (Some(_), Some(_)) => return Err(InvalidAnchorRecord::ColumnsAndImageRegion),
        })
    }
}

impl From<&ImageRegion> for ImageRegionRecord {
    fn from(image_region: &ImageRegion) -> Self {
        let [x, y, width, height] = <[u32; 4]>::from(image_region.region);
        Self {
            image: image_region.image.clone(),
            x,
            y,
            width,
            height,
        }
    }
}

impl TryFrom<ImageRegionRecord> for ImageRegion {
    type Error = InvalidPixelRegion;

    fn try_from(record: ImageRegionRecord) -> Result<Self, Self::Error> {
        Ok(Self {
            image: record.image,
            region: PixelRegion::try_from([record.x, record.y, record.width, record.height])?,
        })
    }
}

impl From<Verdict> for VerdictRecord {
    fn from(verdict: Verdict) -> Self {
        match verdict {
            Verdict::Approved => Self::Approved,
            Verdict::ChangesRequested => Self::ChangesRequested,
            Verdict::Dismissed => Self::Dismissed,
        }
    }
}

impl From<VerdictRecord> for Verdict {
    fn from(record: VerdictRecord) -> Self {
        match record {
            VerdictRecord::Approved => Self::Approved,
            VerdictRecord::ChangesRequested => Self::ChangesRequested,
            VerdictRecord::Dismissed => Self::Dismissed,
        }
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::{annotate_decision, file_lines, review_decision};

    use super::*;

    const GOLDEN_RECORD: &str = r#"{
  "format_version": 3,
  "verdict": "changes_requested",
  "decided_at": "2026-11-29T12:00:00Z",
  "comment": "close, but not yet",
  "annotations": [
    {
      "anchor": {
        "old_and_new": {
          "old": {
            "file": "src/lib.rs",
            "first_line": 10,
            "last_line": 11
          },
          "new": {
            "file": "src/lib.rs",
            "first_line": 12,
            "last_line": 18
          }
        }
      },
      "quote": "fn main() {}",
      "comment": "what to change"
    }
  ]
}"#;

    fn decision() -> Decision {
        review_decision("2026-11-29T12:00:00Z")
    }

    fn decode(json: &str) -> Result<DecisionRecord, UnreadableDecisionRecord> {
        DecisionRecord::try_from(json.as_bytes())
    }

    #[test]
    fn encodes_a_decision_as_the_pinned_on_disk_json() {
        let encoded = DecisionRecord::from(&decision()).to_json().unwrap();

        assert_eq!(String::from_utf8(encoded).unwrap(), GOLDEN_RECORD);
    }

    #[test]
    fn decodes_the_pinned_on_disk_json_back_into_the_decision() {
        let record = decode(GOLDEN_RECORD).unwrap();

        assert_eq!(Decision::try_from(record).unwrap(), decision());
    }

    #[test]
    fn an_annotate_decision_round_trips_with_a_file_anchor_and_no_comment() {
        let annotate = annotate_decision("2026-11-29T12:00:00Z");
        let encoded = DecisionRecord::from(&annotate).to_json().unwrap();

        let decoded = DecisionRecord::try_from(encoded.as_slice()).unwrap();

        assert_eq!(Decision::try_from(decoded).unwrap(), annotate);
    }

    #[test]
    fn an_annotate_anchor_narrowed_to_columns_keeps_them_on_disk() {
        let mut narrowed = annotate_decision("2026-11-29T12:00:00Z");
        narrowed.ruling.annotations[0].anchor = Anchor::File(
            FileSpan::narrowed_to_columns(file_lines("/repo/doc.md", 9, 9), [10, 14]).unwrap(),
        );
        let encoded = DecisionRecord::from(&narrowed).to_json().unwrap();

        let on_disk: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(
            on_disk["annotations"][0]["anchor"],
            serde_json::json!({
                "file": {"file": "/repo/doc.md", "first_line": 9, "last_line": 9, "columns": [10, 14]}
            })
        );
        let decoded = DecisionRecord::try_from(encoded.as_slice()).unwrap();
        assert_eq!(Decision::try_from(decoded).unwrap(), narrowed);
    }

    #[test]
    fn an_annotate_anchor_on_an_image_region_keeps_it_on_disk() {
        let mut on_image = annotate_decision("2026-11-29T12:00:00Z");
        on_image.ruling.annotations[0].anchor = Anchor::File(FileSpan::narrowed_to_image_region(
            file_lines("/repo/doc.md", 12, 12),
            ImageRegion {
                image: "shots/queue.png".to_owned(),
                region: PixelRegion::try_from([40, 120, 300, 80]).unwrap(),
            },
        ));
        let encoded = DecisionRecord::from(&on_image).to_json().unwrap();

        let on_disk: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(
            on_disk["annotations"][0]["anchor"],
            serde_json::json!({
                "file": {
                    "file": "/repo/doc.md", "first_line": 12, "last_line": 12,
                    "image_region": {"image": "shots/queue.png", "x": 40, "y": 120, "width": 300, "height": 80},
                }
            })
        );
        let decoded = DecisionRecord::try_from(encoded.as_slice()).unwrap();
        assert_eq!(Decision::try_from(decoded).unwrap(), on_image);
    }

    #[test]
    fn a_record_written_before_image_regions_still_reads() {
        let before = GOLDEN_RECORD.replace("\"format_version\": 3", "\"format_version\": 2");

        let decoded = decode(&before).unwrap();

        assert_eq!(Decision::try_from(decoded).unwrap(), decision());
    }

    #[test]
    fn a_record_with_an_empty_image_region_is_not_a_decision() {
        let record = r#"{
  "format_version": 3,
  "verdict": "approved",
  "decided_at": "2026-11-29T12:00:00Z",
  "comment": null,
  "annotations": [
    {
      "anchor": {"file": {"file": "/repo/doc.md", "first_line": 9, "last_line": 9,
        "image_region": {"image": "a.png", "x": 0, "y": 0, "width": 0, "height": 4}}},
      "quote": "![a](a.png)",
      "comment": "a nit"
    }
  ]
}"#;

        let error = Decision::try_from(decode(record).unwrap()).unwrap_err();

        assert!(
            error
                .to_string()
                .contains("width and height are at least 1"),
            "{error}"
        );
    }

    #[test]
    fn a_record_with_backwards_columns_on_one_line_is_not_a_decision() {
        let record = r#"{
  "format_version": 2,
  "verdict": "approved",
  "decided_at": "2026-11-29T12:00:00Z",
  "comment": null,
  "annotations": [
    {
      "anchor": {"file": {"file": "/repo/doc.md", "first_line": 9, "last_line": 9, "columns": [14, 10]}},
      "quote": "Ada",
      "comment": "a nit"
    }
  ]
}"#;

        let error = Decision::try_from(decode(record).unwrap()).unwrap_err();

        assert!(
            error.to_string().contains("invalid columns [14, 10]"),
            "{error}"
        );
    }

    #[test]
    fn a_review_decision_anchoring_one_side_round_trips() {
        for lines in [
            DiffLines::Old(file_lines("src/old.rs", 4, 5)),
            DiffLines::New(file_lines("src/new.rs", 4, 7)),
        ] {
            let mut one_side = decision();
            one_side.ruling.annotations[0].anchor = Anchor::Diff(lines);
            let encoded = DecisionRecord::from(&one_side).to_json().unwrap();

            let decoded = DecisionRecord::try_from(encoded.as_slice()).unwrap();

            assert_eq!(Decision::try_from(decoded).unwrap(), one_side);
        }
    }

    #[test]
    fn rejects_a_format_version_it_does_not_know() {
        let error = decode(r#"{"format_version": 4, "shape": "entirely different"}"#).unwrap_err();

        assert!(
            matches!(error, UnreadableDecisionRecord::UnknownFormatVersion(4)),
            "{error:?}"
        );
    }

    #[test]
    fn a_record_with_a_backwards_line_range_is_not_a_decision() {
        let backwards = GOLDEN_RECORD.replace("\"first_line\": 12", "\"first_line\": 19");

        let error = Decision::try_from(decode(&backwards).unwrap()).unwrap_err();

        assert!(
            error.to_string().contains("invalid line range [19, 18]"),
            "{error}"
        );
    }
}
