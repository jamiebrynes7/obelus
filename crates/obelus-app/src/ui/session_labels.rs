use std::path::Path;

use jiff::{SignedDuration, Timestamp};
use obelus_protocol::{DiffStat, SessionSummary, Subject};

pub fn age(created_at: Timestamp, now: Timestamp) -> String {
    let elapsed = now.duration_since(created_at).max(SignedDuration::ZERO);
    let minutes = elapsed.as_mins();
    match minutes {
        0 => "now".to_owned(),
        1..60 => format!("{minutes}m"),
        60..1440 => format!("{}h", minutes / 60),
        _ => format!("{}d", minutes / 1440),
    }
}

pub fn kind_and_size(session: &SessionSummary) -> String {
    let kind = kind_label(&session.metadata.filing.subject);
    match &session.metadata.filing.subject {
        Subject::Annotate { path } => format!("{kind} · {}", file_name(path)),
        Subject::Review => match session.diff_stat {
            Some(stat) => format!("{kind} · {}", diff_stat_label(stat)),
            None => kind.to_owned(),
        },
    }
}

pub fn kind_label(subject: &Subject) -> &'static str {
    match subject {
        Subject::Annotate { .. } => "Annotate",
        Subject::Review => "Review",
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

fn diff_stat_label(stat: DiffStat) -> String {
    let files = match stat.files {
        1 => "1 file".to_owned(),
        files => format!("{files} files"),
    };
    format!("{files} · +{} −{}", stat.additions, stat.deletions)
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::{annotate_filing, review_filing, summary};

    use super::*;

    fn at(timestamp: &str) -> Timestamp {
        timestamp.parse().unwrap()
    }

    #[test]
    fn age_is_the_largest_whole_unit_elapsed() {
        let created = at("2026-12-01T10:00:00Z");
        for (now, expected) in [
            ("2026-12-01T10:00:59Z", "now"),
            ("2026-12-01T10:01:00Z", "1m"),
            ("2026-12-01T10:59:59Z", "59m"),
            ("2026-12-01T11:00:00Z", "1h"),
            ("2026-12-02T09:59:59Z", "23h"),
            ("2026-12-02T10:00:00Z", "1d"),
            ("2026-12-11T10:00:00Z", "10d"),
        ] {
            assert_eq!(age(created, at(now)), expected, "{now}");
        }
    }

    #[test]
    fn a_session_filed_after_now_reads_as_now() {
        assert_eq!(
            age(at("2026-12-01T10:05:00Z"), at("2026-12-01T10:00:00Z")),
            "now"
        );
    }

    #[test]
    fn an_annotation_shows_its_file_name() {
        let session = summary(
            "ob-k3f9q2",
            "2026-12-01T10:00:00Z",
            annotate_filing("Spec", "/repos/alpha"),
        );

        assert_eq!(kind_and_size(&session), "Annotate · doc.md");
    }

    #[test]
    fn a_review_shows_its_file_count_and_changed_lines() {
        let mut session = summary(
            "ob-k3f9q2",
            "2026-12-01T10:00:00Z",
            review_filing("Diff", "/repos/alpha"),
        );
        session.diff_stat = Some(DiffStat {
            files: 3,
            additions: 12,
            deletions: 4,
        });

        assert_eq!(kind_and_size(&session), "Review · 3 files · +12 −4");
    }

    #[test]
    fn a_single_file_review_is_not_pluralised() {
        let session = summary(
            "ob-k3f9q2",
            "2026-12-01T10:00:00Z",
            review_filing("Diff", "/repos/alpha"),
        );

        assert_eq!(kind_and_size(&session), "Review · 1 file · +1 −1");
    }

    #[test]
    fn a_review_without_a_diff_stat_shows_its_kind_alone() {
        let mut session = summary(
            "ob-k3f9q2",
            "2026-12-01T10:00:00Z",
            review_filing("Diff", "/repos/alpha"),
        );
        session.diff_stat = None;

        assert_eq!(kind_and_size(&session), "Review");
    }
}
