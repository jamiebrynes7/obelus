use std::path::{Path, PathBuf};

use jiff::Timestamp;

use crate::{
    Anchor, Annotation, Decision, DiffLines, DiffStat, FileLines, Filing, LineRange, NewSession,
    Ruling, SessionId, SessionMetadata, SessionSummary, Subject, Title, Verdict,
};

pub const MARKDOWN_SNAPSHOT: &str = "# Doc\n";

pub const PATCH_SNAPSHOT: &str =
    "diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-old\n+new\n";

pub const PATCH_SNAPSHOT_DIFF_STAT: DiffStat = DiffStat {
    files: 1,
    additions: 1,
    deletions: 1,
};

pub fn annotate_filing(title: &str, group: impl AsRef<Path>) -> Filing {
    let group = group.as_ref();
    Filing {
        title: Title::try_from(title.to_owned()).expect("fixture title is not blank"),
        group: group.to_path_buf(),
        subject: Subject::Annotate {
            path: group.join("doc.md"),
        },
    }
}

pub fn annotate_session(title: &str, group: impl AsRef<Path>) -> NewSession {
    NewSession {
        filing: annotate_filing(title, group),
        snapshot: MARKDOWN_SNAPSHOT.to_owned(),
        description: None,
    }
}

pub fn review_filing(title: &str, group: impl AsRef<Path>) -> Filing {
    Filing {
        title: Title::try_from(title.to_owned()).expect("fixture title is not blank"),
        group: group.as_ref().to_path_buf(),
        subject: Subject::Review,
    }
}

pub fn review_session(title: &str, group: impl AsRef<Path>) -> NewSession {
    NewSession {
        filing: review_filing(title, group),
        snapshot: PATCH_SNAPSHOT.to_owned(),
        description: None,
    }
}

pub fn session_id(id: &str) -> SessionId {
    SessionId::try_from(id.to_owned()).expect("fixture session id is well formed")
}

pub fn metadata(id: &str, created_at: &str, filing: Filing) -> SessionMetadata {
    SessionMetadata {
        id: session_id(id),
        created_at: timestamp(created_at),
        filing,
    }
}

pub fn summary(id: &str, created_at: &str, filing: Filing) -> SessionSummary {
    SessionSummary {
        diff_stat: match filing.subject {
            Subject::Annotate { .. } => None,
            Subject::Review => Some(PATCH_SNAPSHOT_DIFF_STAT),
        },
        metadata: metadata(id, created_at, filing),
        decision: None,
    }
}

pub fn decided(summary: SessionSummary, decision: Decision) -> SessionSummary {
    SessionSummary {
        decision: Some(decision),
        ..summary
    }
}

pub fn review_decision(decided_at: &str) -> Decision {
    Decision {
        ruling: Ruling {
            verdict: Verdict::ChangesRequested,
            comment: Some("close, but not yet".to_owned()),
            annotations: vec![Annotation {
                anchor: Anchor::Diff(DiffLines::OldAndNew {
                    old: file_lines("src/lib.rs", 10, 11),
                    new: file_lines("src/lib.rs", 12, 18),
                }),
                quote: "fn main() {}".to_owned(),
                comment: "what to change".to_owned(),
            }],
        },
        decided_at: timestamp(decided_at),
    }
}

pub fn annotate_decision(decided_at: &str) -> Decision {
    Decision {
        ruling: Ruling {
            verdict: Verdict::Approved,
            comment: None,
            annotations: vec![Annotation {
                anchor: Anchor::File(file_lines("/repo/doc.md", 3, 3).into()),
                quote: "Some prose.".to_owned(),
                comment: "a nit".to_owned(),
            }],
        },
        decided_at: timestamp(decided_at),
    }
}

pub fn file_lines(file: impl Into<PathBuf>, first: u32, last: u32) -> FileLines {
    FileLines {
        file: file.into(),
        lines: lines(first, last),
    }
}

pub fn lines(first: u32, last: u32) -> LineRange {
    LineRange::try_from([first, last]).expect("fixture line range is well formed")
}

fn timestamp(timestamp: &str) -> Timestamp {
    timestamp.parse().expect("fixture timestamp is a timestamp")
}
