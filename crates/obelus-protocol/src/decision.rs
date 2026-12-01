use std::path::PathBuf;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Approved,
    ChangesRequested,
    Dismissed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Old,
    New,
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
pub struct Annotation {
    pub file: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<Side>,
    pub lines: LineRange,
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
    use crate::test_support::{annotate_decision, review_decision};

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
                    "file": "src/lib.rs",
                    "side": "new",
                    "lines": [12, 18],
                    "quote": "fn main() {}",
                    "comment": "what to change",
                }],
            })
        );
        assert_eq!(serde_json::from_value::<Decision>(json).unwrap(), decision);
    }

    #[test]
    fn an_annotate_decision_omits_side_and_an_absent_comment() {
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
