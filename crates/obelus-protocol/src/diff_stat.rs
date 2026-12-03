use serde::{Deserialize, Serialize};

use crate::Subject;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffStat {
    pub files: u32,
    pub additions: u32,
    pub deletions: u32,
}

#[derive(Default)]
struct HunkRemaining {
    old: u32,
    new: u32,
}

impl HunkRemaining {
    fn parse_header(line: &str) -> Option<Self> {
        let ranges = line.strip_prefix("@@ -")?.split(" @@").next()?;
        let (old, new) = ranges.split_once(" +")?;
        Some(Self {
            old: range_length(old)?,
            new: range_length(new)?,
        })
    }

    fn is_exhausted(&self) -> bool {
        self.old == 0 && self.new == 0
    }
}

fn range_length(range: &str) -> Option<u32> {
    match range.split_once(',') {
        Some((_, length)) => length.parse().ok(),
        None => range.parse::<u32>().ok().map(|_| 1),
    }
}

impl DiffStat {
    pub fn of_snapshot(subject: &Subject, snapshot: &str) -> Option<Self> {
        match subject {
            Subject::Annotate { .. } => None,
            Subject::Review => Self::of_patch(snapshot),
        }
    }

    pub fn of_patch(patch: &str) -> Option<Self> {
        let mut stat = Self::default();
        let mut hunk = HunkRemaining::default();
        let mut in_git_file_header = false;
        let mut lines = patch.lines().peekable();
        while let Some(line) = lines.next() {
            if !hunk.is_exhausted() {
                stat.count_hunk_line(line, &mut hunk)?;
                continue;
            }
            if line.starts_with("diff --git ") {
                stat.files += 1;
                in_git_file_header = true;
            } else if line.starts_with("--- ")
                && !in_git_file_header
                && lines.peek().is_some_and(|next| next.starts_with("+++ "))
            {
                stat.files += 1;
            } else if line.starts_with('+') && !line.starts_with("+++ ") {
                return None;
            } else if line.starts_with("@@") {
                if stat.files == 0 {
                    return None;
                }
                hunk = HunkRemaining::parse_header(line)?;
                in_git_file_header = false;
            }
        }
        (stat.files > 0 && hunk.is_exhausted()).then_some(stat)
    }

    fn count_hunk_line(&mut self, line: &str, hunk: &mut HunkRemaining) -> Option<()> {
        match line.as_bytes().first() {
            Some(b'+') => {
                self.additions += 1;
                hunk.new = hunk.new.checked_sub(1)?;
            }
            Some(b'-') => {
                self.deletions += 1;
                hunk.old = hunk.old.checked_sub(1)?;
            }
            Some(b'\\') => {}
            _ => {
                hunk.old = hunk.old.checked_sub(1)?;
                hunk.new = hunk.new.checked_sub(1)?;
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stat(files: u32, additions: u32, deletions: u32) -> DiffStat {
        DiffStat {
            files,
            additions,
            deletions,
        }
    }

    #[test]
    fn counts_each_git_file_and_its_changed_lines() {
        let patch = "\
diff --git a/a.txt b/a.txt
--- a/a.txt
+++ b/a.txt
@@ -1,2 +1,3 @@
 kept
-old
+new
+added
diff --git a/b.txt b/b.txt
--- a/b.txt
+++ b/b.txt
@@ -1 +1 @@
-gone
+here
";
        assert_eq!(DiffStat::of_patch(patch), Some(stat(2, 3, 2)));
    }

    #[test]
    fn a_changed_line_that_looks_like_a_file_header_is_counted_as_a_change() {
        let patch = "\
--- a/q.sql
+++ b/q.sql
@@ -1,2 +1,2 @@
--- the old comment
+++ the new comment
 select 1;
";
        assert_eq!(DiffStat::of_patch(patch), Some(stat(1, 1, 1)));
    }

    #[test]
    fn counts_files_in_a_plain_unified_diff_without_git_headers() {
        let patch = "\
--- a/a.txt
+++ b/a.txt
@@ -1 +1 @@
-old
+new
--- a/b.txt
+++ b/b.txt
@@ -0,0 +1,2 @@
+one
+two
";
        assert_eq!(DiffStat::of_patch(patch), Some(stat(2, 3, 1)));
    }

    #[test]
    fn a_git_file_without_hunks_still_counts_as_a_file() {
        let patch = "\
diff --git a/logo.png b/logo.png
Binary files a/logo.png and b/logo.png differ
diff --git a/old.txt b/new.txt
similarity index 100%
rename from old.txt
rename to new.txt
";
        assert_eq!(DiffStat::of_patch(patch), Some(stat(2, 0, 0)));
    }

    #[test]
    fn a_no_newline_marker_is_not_a_changed_line() {
        let patch = "\
--- a/a.txt
+++ b/a.txt
@@ -1 +1 @@
-old
\\ No newline at end of file
+new
\\ No newline at end of file
";
        assert_eq!(DiffStat::of_patch(patch), Some(stat(1, 1, 1)));
    }

    #[test]
    fn a_hunk_before_any_file_header_is_not_counted() {
        assert_eq!(DiffStat::of_patch("@@ -1 +1 @@\n-old\n+new\n"), None);
    }

    #[test]
    fn text_that_is_not_a_diff_is_not_counted() {
        for prose in ["just some prose\n", "Some note\n--- \nmore\n"] {
            assert_eq!(DiffStat::of_patch(prose), None, "{prose:?}");
        }
    }

    #[test]
    fn a_line_that_starts_like_a_hunk_but_is_not_one_makes_the_patch_unreadable() {
        for header in [
            "@@ this is not a hunk header @@",
            "@@ -1,99999999999 +1 @@",
            "@@@ -1 -1 +1 @@@",
        ] {
            let patch = format!("--- a/a.txt\n+++ b/a.txt\n{header}\n-old\n+new\n");
            assert_eq!(DiffStat::of_patch(&patch), None, "{header}");
        }
    }

    #[test]
    fn a_hunk_shorter_than_its_header_says_makes_the_patch_unreadable() {
        let patch = "--- a/a.txt\n+++ b/a.txt\n@@ -1,5 +1,5 @@\n-old\n+new\n";
        assert_eq!(DiffStat::of_patch(patch), None);
    }

    #[test]
    fn a_hunk_longer_than_its_header_says_makes_the_patch_unreadable() {
        let patch = "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-old\n+new\n+extra\n";
        assert_eq!(DiffStat::of_patch(patch), None);
    }

    #[test]
    fn only_a_review_snapshot_has_a_diff_stat() {
        let patch = "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-old\n+new\n";
        let annotate = Subject::Annotate {
            path: "/repo/doc.md".into(),
        };

        assert_eq!(
            DiffStat::of_snapshot(&Subject::Review, patch),
            Some(stat(1, 1, 1))
        );
        assert_eq!(DiffStat::of_snapshot(&annotate, patch), None);
    }

    #[test]
    fn serializes_as_counts() {
        assert_eq!(
            serde_json::to_value(stat(2, 10, 3)).unwrap(),
            serde_json::json!({"files": 2, "additions": 10, "deletions": 3})
        );
    }
}
