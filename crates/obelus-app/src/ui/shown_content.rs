use gpui_kit::component::diff::{DiffFile, DiffMode};
use gpui_kit::{App, SharedString};

use crate::content::{MarkdownDoc, SessionContent};
use crate::ui::diff::ReviewDiff;

pub enum ShownContent<Diff = ReviewDiff> {
    Markdown(MarkdownDoc),
    Diff(Diff),
    EmptyPatch,
    UnparsedPatch {
        source: SharedString,
        error: SharedString,
    },
}

pub type ParsedContent = ShownContent<Vec<DiffFile>>;

impl ParsedContent {
    pub fn parse(content: SessionContent) -> Self {
        match content {
            SessionContent::Annotate(doc) => Self::Markdown(doc),
            SessionContent::Review { patch } => match DiffFile::parse(&patch) {
                Ok(files) if files.is_empty() => Self::EmptyPatch,
                Ok(files) => Self::Diff(files),
                Err(error) => Self::UnparsedPatch {
                    error: error.to_string().into(),
                    source: patch.into(),
                },
            },
        }
    }

    pub fn show(self, diff_mode: DiffMode, cx: &mut App) -> ShownContent {
        match self {
            Self::Markdown(doc) => ShownContent::Markdown(doc),
            Self::Diff(files) => ShownContent::Diff(ReviewDiff::new(files, diff_mode, cx)),
            Self::EmptyPatch => ShownContent::EmptyPatch,
            Self::UnparsedPatch { source, error } => ShownContent::UnparsedPatch { source, error },
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;
    use gpui_kit::component::diff::DiffFileStatus;
    use obelus_protocol::DiffStat;

    use super::*;

    const TWO_FILES: &str = include_str!("../../tests/fixtures/two-files.patch");
    const MALFORMED: &str = include_str!("../../tests/fixtures/malformed.patch");

    type FileOutline = (String, DiffFileStatus, usize, usize);

    enum Outline {
        Files(Vec<FileOutline>),
        Empty,
        Unparsed { source: String, error: String },
    }

    fn show(patch: &str, cx: &mut TestAppContext) -> Outline {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let review = SessionContent::Review {
                patch: patch.to_owned(),
            };
            match ParsedContent::parse(review).show(DiffMode::default(), cx) {
                ShownContent::Diff(review) => Outline::Files(
                    review
                        .state()
                        .read(cx)
                        .files()
                        .iter()
                        .map(|file| {
                            (
                                file.path().to_string(),
                                file.status(),
                                file.additions(),
                                file.deletions(),
                            )
                        })
                        .collect(),
                ),
                ShownContent::EmptyPatch => Outline::Empty,
                ShownContent::UnparsedPatch { source, error } => Outline::Unparsed {
                    source: source.to_string(),
                    error: error.to_string(),
                },
                ShownContent::Markdown(_) => panic!("a review session was shown as a doc"),
            }
        })
    }

    fn files(outline: Outline) -> Vec<FileOutline> {
        match outline {
            Outline::Files(files) => files,
            Outline::Unparsed { error, .. } => panic!("the patch did not parse: {error}"),
            Outline::Empty => panic!("the patch was empty"),
        }
    }

    fn parse_error(outline: Outline) -> (String, String) {
        match outline {
            Outline::Unparsed { source, error } => (source, error),
            Outline::Files(files) => panic!("the patch parsed into {} files", files.len()),
            Outline::Empty => panic!("the patch was empty"),
        }
    }

    #[gpui_kit::test]
    fn each_file_of_a_patch_is_shown_in_patch_order(cx: &mut TestAppContext) {
        assert_eq!(
            files(show(TWO_FILES, cx)),
            [
                ("src/queue.rs".to_owned(), DiffFileStatus::Modified, 1, 1),
                ("notes.txt".to_owned(), DiffFileStatus::Added, 2, 0),
            ]
        );
    }

    #[gpui_kit::test]
    fn the_diff_stat_obelusd_sends_counts_what_the_shown_diff_shows(cx: &mut TestAppContext) {
        let shown = files(show(TWO_FILES, cx));
        let count = |lines: usize| u32::try_from(lines).expect("fixture line counts fit a u32");

        assert_eq!(
            DiffStat::of_patch(TWO_FILES),
            Some(DiffStat {
                files: count(shown.len()),
                additions: count(shown.iter().map(|(_, _, added, _)| added).sum()),
                deletions: count(shown.iter().map(|(_, _, _, deleted)| deleted).sum()),
            })
        );
    }

    #[test]
    fn obelusd_sends_no_diff_stat_for_a_patch_the_app_cannot_show() {
        assert_eq!(DiffStat::of_patch(MALFORMED), None);
    }

    #[gpui_kit::test]
    fn a_malformed_patch_is_shown_as_its_source_with_the_line_it_broke_on(cx: &mut TestAppContext) {
        assert_eq!(
            parse_error(show(MALFORMED, cx)),
            (
                MALFORMED.to_owned(),
                "patch line 4: invalid hunk header".to_owned()
            )
        );
    }

    #[gpui_kit::test]
    fn text_that_is_not_a_diff_is_not_shown_as_one(cx: &mut TestAppContext) {
        let (_, error) = parse_error(show("just some prose\n", cx));

        assert_eq!(error, "patch line 1: expected a unified or Git diff");
    }

    #[gpui_kit::test]
    fn a_hunk_without_a_file_header_is_not_shown_as_a_diff(cx: &mut TestAppContext) {
        let (_, error) = parse_error(show("@@ -1 +1 @@\n-old\n+new\n", cx));

        assert_eq!(error, "patch line 1: hunk has no file header");
    }

    #[gpui_kit::test]
    fn a_hunk_shorter_than_its_header_says_is_not_shown_as_a_diff(cx: &mut TestAppContext) {
        let truncated = TWO_FILES.replace("+second note\n", "");

        let (_, error) = parse_error(show(&truncated, cx));

        assert_eq!(
            error,
            "patch line 18: hunk ended before its declared line counts"
        );
    }

    #[gpui_kit::test]
    fn a_patch_with_no_files_is_shown_as_empty(cx: &mut TestAppContext) {
        for patch in ["", "\n", "  \n\n"] {
            assert!(
                matches!(show(patch, cx), Outline::Empty),
                "{patch:?} was not shown as empty"
            );
        }
    }
}
