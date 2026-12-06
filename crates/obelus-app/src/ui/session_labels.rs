use std::path::Path;

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use obelus_protocol::{DiffStat, SessionSummary, Subject};

use crate::ui::line_counts::{CountedLabel, LineCounts};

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

pub fn relative_day(at: Timestamp, now: Timestamp, zone: &TimeZone) -> String {
    let zoned = at.to_zoned_datetime(zone.clone());
    let today = now.to_zoned_datetime(zone.clone()).date();
    let day = zoned.date();
    let time = zoned.strftime("%H:%M");
    if day == today {
        format!("Today at {time}")
    } else if today.yesterday().ok() == Some(day) {
        format!("Yesterday at {time}")
    } else if day.year() == today.year() {
        format!("{} at {time}", zoned.strftime("%-d %b"))
    } else {
        zoned.strftime("%-d %b %Y").to_string()
    }
}

pub fn kind_and_size(session: &SessionSummary) -> CountedLabel {
    let kind = kind_label(&session.metadata.filing.subject);
    match &session.metadata.filing.subject {
        Subject::Annotate { path } => CountedLabel::plain(format!("{kind} · {}", file_name(path))),
        Subject::Review => match session.diff_stat {
            Some(stat) => CountedLabel::ending_in(
                format!("{kind} · {} · ", file_count(stat)),
                LineCounts::of_stat(stat),
            ),
            None => CountedLabel::plain(kind.to_owned()),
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

fn file_count(stat: DiffStat) -> String {
    match stat.files {
        1 => "1 file".to_owned(),
        files => format!("{files} files"),
    }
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

    fn relative_day_in(zone: &TimeZone, moment: &str, now: &str) -> String {
        relative_day(at(moment), at(now), zone)
    }

    #[test]
    fn a_moment_names_its_day_relative_to_now() {
        let now = "2026-12-05T15:00:00Z";
        for (moment, expected) in [
            ("2026-12-05T00:00:00Z", "Today at 00:00"),
            ("2026-12-05T14:32:00Z", "Today at 14:32"),
            ("2026-12-04T23:59:00Z", "Yesterday at 23:59"),
            ("2026-12-04T00:00:00Z", "Yesterday at 00:00"),
            ("2026-12-03T09:05:00Z", "3 Dec at 09:05"),
            ("2026-01-01T00:00:00Z", "1 Jan at 00:00"),
            ("2025-12-31T23:59:00Z", "31 Dec 2025"),
            ("2026-12-06T09:00:00Z", "6 Dec at 09:00"),
            ("2027-01-01T00:00:00Z", "1 Jan 2027"),
        ] {
            assert_eq!(
                relative_day_in(&TimeZone::UTC, moment, now),
                expected,
                "{moment}"
            );
        }
    }

    #[test]
    fn a_moment_reads_its_day_in_the_given_time_zone() {
        let tokyo = TimeZone::fixed(jiff::tz::offset(9));

        assert_eq!(
            relative_day_in(&tokyo, "2026-12-04T16:00:00Z", "2026-12-05T03:00:00Z"),
            "Today at 01:00"
        );
    }

    #[test]
    fn an_annotation_shows_its_file_name() {
        let session = summary(
            "ob-k3f9q2",
            "2026-12-01T10:00:00Z",
            annotate_filing("Spec", "/repos/alpha"),
        );

        assert_eq!(kind_and_size(&session).text(), "Annotate · doc.md");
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

        assert_eq!(kind_and_size(&session).text(), "Review · 3 files · +12 −4");
    }

    #[test]
    fn a_single_file_review_is_not_pluralised() {
        let session = summary(
            "ob-k3f9q2",
            "2026-12-01T10:00:00Z",
            review_filing("Diff", "/repos/alpha"),
        );

        assert_eq!(kind_and_size(&session).text(), "Review · 1 file · +1 −1");
    }

    #[test]
    fn a_review_without_a_diff_stat_shows_its_kind_alone() {
        let mut session = summary(
            "ob-k3f9q2",
            "2026-12-01T10:00:00Z",
            review_filing("Diff", "/repos/alpha"),
        );
        session.diff_stat = None;

        assert_eq!(kind_and_size(&session).text(), "Review");
    }
}
