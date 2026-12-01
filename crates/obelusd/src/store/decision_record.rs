use std::path::PathBuf;

use jiff::Timestamp;
use obelus_protocol::{Annotation, Decision, InvalidLineRange, LineRange, Ruling, Side, Verdict};
use serde::{Deserialize, Serialize};

const DECISION_RECORD_FORMAT_VERSION: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum UnreadableDecisionRecord {
    #[error("malformed decision record: {0}")]
    Malformed(#[from] serde_json::Error),
    #[error("unknown decision record format version {0}")]
    UnknownFormatVersion(u32),
}

#[derive(Debug, thiserror::Error)]
#[error("decision record has an invalid annotation: {0}")]
pub struct InvalidDecisionRecord(#[from] InvalidLineRange);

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
    file: PathBuf,
    side: Option<SideRecord>,
    first_line: u32,
    last_line: u32,
    quote: String,
    comment: String,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SideRecord {
    Old,
    New,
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
        if format_version != DECISION_RECORD_FORMAT_VERSION {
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
        let [first_line, last_line] = <[u32; 2]>::from(annotation.lines);
        Self {
            file: annotation.file.clone(),
            side: annotation.side.map(SideRecord::from),
            first_line,
            last_line,
            quote: annotation.quote.clone(),
            comment: annotation.comment.clone(),
        }
    }
}

impl TryFrom<AnnotationRecord> for Annotation {
    type Error = InvalidLineRange;

    fn try_from(record: AnnotationRecord) -> Result<Self, Self::Error> {
        Ok(Self {
            file: record.file,
            side: record.side.map(Side::from),
            lines: LineRange::try_from([record.first_line, record.last_line])?,
            quote: record.quote,
            comment: record.comment,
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

impl From<Side> for SideRecord {
    fn from(side: Side) -> Self {
        match side {
            Side::Old => Self::Old,
            Side::New => Self::New,
        }
    }
}

impl From<SideRecord> for Side {
    fn from(record: SideRecord) -> Self {
        match record {
            SideRecord::Old => Self::Old,
            SideRecord::New => Self::New,
        }
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::{annotate_decision, review_decision};

    use super::*;

    const GOLDEN_RECORD: &str = r#"{
  "format_version": 1,
  "verdict": "changes_requested",
  "decided_at": "2026-11-29T12:00:00Z",
  "comment": "close, but not yet",
  "annotations": [
    {
      "file": "src/lib.rs",
      "side": "new",
      "first_line": 12,
      "last_line": 18,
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
    fn an_annotate_decision_round_trips_without_a_side_or_comment() {
        let annotate = annotate_decision("2026-11-29T12:00:00Z");
        let encoded = DecisionRecord::from(&annotate).to_json().unwrap();

        let decoded = DecisionRecord::try_from(encoded.as_slice()).unwrap();

        assert_eq!(Decision::try_from(decoded).unwrap(), annotate);
    }

    #[test]
    fn rejects_a_format_version_it_does_not_know() {
        let error = decode(r#"{"format_version": 2, "shape": "entirely different"}"#).unwrap_err();

        assert!(
            matches!(error, UnreadableDecisionRecord::UnknownFormatVersion(2)),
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
