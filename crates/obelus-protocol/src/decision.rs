use std::path::PathBuf;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileLines {
    pub file: PathBuf,
    pub lines: LineRange,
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
    File(FileLines),
    Diff(DiffLines),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MisfittingAnchor {
    #[error("an annotation on a review must anchor `old`, `new` or both")]
    ReviewNeedsDiffLines,
    #[error("an annotation on an annotate session must anchor `file` and `lines`")]
    AnnotateNeedsFileLines,
}

impl Anchor {
    pub fn fit(&self, subject: &Subject) -> Result<(), MisfittingAnchor> {
        match (self, subject) {
            (Self::File(_), Subject::Annotate { .. }) | (Self::Diff(_), Subject::Review) => Ok(()),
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
}

impl TryFrom<AnchorFields> for Anchor {
    type Error = InvalidAnchor;

    fn try_from(fields: AnchorFields) -> Result<Self, Self::Error> {
        let file_lines = match (fields.file, fields.lines) {
            (Some(file), Some(lines)) => Some(FileLines { file, lines }),
            (None, None) => None,
            _ => return Err(InvalidAnchor::Missing),
        };
        match (file_lines, fields.old, fields.new) {
            (Some(lines), None, None) => Ok(Self::File(lines)),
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
            old: None,
            new: None,
        };
        match anchor {
            Anchor::File(FileLines { file, lines }) => Self {
                file: Some(file),
                lines: Some(lines),
                ..none
            },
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
    use crate::test_support::{annotate_decision, file_lines, review_decision};

    #[test]
    fn a_file_anchor_fits_only_an_annotate_session_and_a_diff_anchor_only_a_review() {
        let file = Anchor::File(file_lines("/repo/doc.md", 3, 3));
        let diff = Anchor::Diff(DiffLines::New(file_lines("src/lib.rs", 1, 2)));
        let annotate = Subject::Annotate {
            path: PathBuf::from("/repo/doc.md"),
        };

        assert_eq!(
            [
                file.fit(&annotate),
                diff.fit(&Subject::Review),
                file.fit(&Subject::Review),
                diff.fit(&annotate),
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
}
