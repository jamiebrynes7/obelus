use std::path::Path;

use crate::{Filing, NewSession, SessionId, SessionMetadata, SessionSummary, Subject, Title};

pub const MARKDOWN_SNAPSHOT: &str = "# Doc\n";

pub const PATCH_SNAPSHOT: &str =
    "diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-old\n+new\n";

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
    }
}

pub fn session_id(id: &str) -> SessionId {
    SessionId::try_from(id.to_owned()).expect("fixture session id is well formed")
}

pub fn metadata(id: &str, created_at: &str, filing: Filing) -> SessionMetadata {
    SessionMetadata {
        id: session_id(id),
        created_at: created_at
            .parse()
            .expect("fixture created_at is a timestamp"),
        filing,
    }
}

pub fn summary(id: &str, created_at: &str, filing: Filing) -> SessionSummary {
    SessionSummary {
        metadata: metadata(id, created_at, filing),
    }
}
