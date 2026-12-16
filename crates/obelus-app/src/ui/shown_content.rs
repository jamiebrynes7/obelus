use gpui_kit::{App, SharedString};
use obelus_diff::{DiffFile, DiffMode};

use crate::content::{AnnotatedDoc, SessionContent, markdown_as_plain_text};
use crate::ui::diff::{ReviewDiff, ShownLines};
use crate::ui::matches::Findable;
use crate::ui::reviewed_files::ReviewedFiles;
use crate::ui::shown_doc::ShownDoc;

pub enum ShownContent<Diff = ReviewDiff, Doc = ShownDoc> {
    Annotate(Doc),
    Review {
        description: Option<ReviewDescription>,
        patch: ShownPatch<Diff>,
    },
}

pub enum ShownPatch<Diff> {
    Diff(Diff),
    Empty,
    Unparsed {
        source: SharedString,
        error: SharedString,
    },
}

pub struct ReviewDescription {
    markdown: SharedString,
    accessible_name: SharedString,
    pub collapsed: bool,
}

impl ReviewDescription {
    fn expanded(markdown: String) -> Self {
        let accessible_name = markdown_as_plain_text(&markdown);
        Self {
            markdown: markdown.into(),
            accessible_name: accessible_name.into(),
            collapsed: false,
        }
    }

    pub fn markdown(&self) -> &SharedString {
        &self.markdown
    }

    pub fn accessible_name(&self) -> &SharedString {
        &self.accessible_name
    }
}

pub type ParsedContent = ShownContent<Vec<DiffFile>, AnnotatedDoc>;

impl ParsedContent {
    pub fn parse(content: SessionContent) -> Self {
        match content {
            SessionContent::Annotate(doc) => Self::Annotate(doc),
            SessionContent::Review { patch, description } => Self::Review {
                description: description.map(ReviewDescription::expanded),
                patch: match DiffFile::parse(&patch) {
                    Ok(files) if files.is_empty() => ShownPatch::Empty,
                    Ok(files) => ShownPatch::Diff(files),
                    Err(error) => ShownPatch::Unparsed {
                        error: error.to_string().into(),
                        source: patch.into(),
                    },
                },
            },
        }
    }

    pub fn show(
        self,
        diff_mode: DiffMode,
        shown_lines: ShownLines,
        reviewed_files: &ReviewedFiles,
        cx: &mut App,
    ) -> ShownContent {
        match self {
            Self::Annotate(annotated) => ShownContent::Annotate(ShownDoc::new(annotated, cx)),
            Self::Review { description, patch } => ShownContent::Review {
                description,
                patch: match patch {
                    ShownPatch::Diff(files) => ShownPatch::Diff(ReviewDiff::new(
                        files,
                        diff_mode,
                        shown_lines,
                        reviewed_files,
                        cx,
                    )),
                    ShownPatch::Empty => ShownPatch::Empty,
                    ShownPatch::Unparsed { source, error } => {
                        ShownPatch::Unparsed { source, error }
                    }
                },
            },
        }
    }
}

impl ShownContent {
    pub fn findable(&self) -> Option<&dyn Findable> {
        match self {
            Self::Annotate(doc) => Some(doc),
            Self::Review { .. } => self.shown_diff().map(|diff| diff as &dyn Findable),
        }
    }

    pub fn findable_mut(&mut self) -> Option<&mut dyn Findable> {
        match self {
            Self::Annotate(doc) => Some(doc),
            Self::Review { .. } => self.shown_diff_mut().map(|diff| diff as &mut dyn Findable),
        }
    }
}

impl<Diff, Doc> ShownContent<Diff, Doc> {
    pub fn shown_doc(&self) -> Option<&Doc> {
        match self {
            Self::Annotate(doc) => Some(doc),
            Self::Review { .. } => None,
        }
    }

    pub fn shown_doc_mut(&mut self) -> Option<&mut Doc> {
        match self {
            Self::Annotate(doc) => Some(doc),
            Self::Review { .. } => None,
        }
    }

    pub fn shown_diff(&self) -> Option<&Diff> {
        match self {
            Self::Review {
                patch: ShownPatch::Diff(diff),
                ..
            } => Some(diff),
            _ => None,
        }
    }

    pub fn shown_diff_mut(&mut self) -> Option<&mut Diff> {
        match self {
            Self::Review {
                patch: ShownPatch::Diff(diff),
                ..
            } => Some(diff),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;
    use obelus_diff::DiffFileStatus;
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
            obelus_diff::init(cx);
            let review = SessionContent::Review {
                patch: patch.to_owned(),
                description: None,
            };
            let ShownContent::Review { patch, .. } = ParsedContent::parse(review).show(
                DiffMode::default(),
                ShownLines::AroundChanges,
                &ReviewedFiles::default(),
                cx,
            ) else {
                panic!("a review session was shown as a doc");
            };
            match patch {
                ShownPatch::Diff(review) => Outline::Files(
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
                ShownPatch::Empty => Outline::Empty,
                ShownPatch::Unparsed { source, error } => Outline::Unparsed {
                    source: source.to_string(),
                    error: error.to_string(),
                },
            }
        })
    }

    fn description_of(description: Option<&str>) -> Option<(String, String, bool)> {
        let review = SessionContent::Review {
            patch: TWO_FILES.to_owned(),
            description: description.map(str::to_owned),
        };
        match ParsedContent::parse(review) {
            ShownContent::Review { description, .. } => description.map(|description| {
                (
                    description.markdown.to_string(),
                    description.accessible_name.to_string(),
                    description.collapsed,
                )
            }),
            ShownContent::Annotate(_) => panic!("a review session was shown as a doc"),
        }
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

    #[test]
    fn a_review_description_is_shown_expanded_when_the_review_opens() {
        assert_eq!(
            description_of(Some("Start with `queue.rs`.\n")),
            Some((
                "Start with `queue.rs`.\n".to_owned(),
                "Start with queue.rs.".to_owned(),
                false
            ))
        );
    }

    #[test]
    fn a_review_descriptions_accessible_name_is_its_markdown_as_plain_text() {
        let markdown =
            "# Why\n\nStart *here*, then read [the spec](docs/spec.md).\n\n- one\n- two\n";

        let (_, accessible_name, _) = description_of(Some(markdown)).unwrap();

        assert_eq!(
            accessible_name,
            "Why Start here, then read the spec. one two"
        );
    }

    #[test]
    fn a_review_without_a_description_shows_none() {
        assert_eq!(description_of(None), None);
    }

    #[gpui_kit::test]
    fn each_file_of_a_patch_is_shown(cx: &mut TestAppContext) {
        assert_eq!(
            files(show(TWO_FILES, cx)),
            [
                ("src/queue.rs".to_owned(), DiffFileStatus::Modified, 1, 1),
                ("notes.txt".to_owned(), DiffFileStatus::Added, 2, 0),
            ]
        );
    }

    fn added(path: &str) -> String {
        format!(
            "diff --git a/{path} b/{path}\nnew file mode 100644\n--- /dev/null\n+++ b/{path}\n@@ -0,0 +1 @@\n+line\n"
        )
    }

    #[gpui_kit::test]
    fn a_patchs_files_are_shown_in_the_file_trees_order(cx: &mut TestAppContext) {
        let patch = ["CLAUDE.md", "flake.nix", "nix/checks/deny-plannotator.nix"]
            .map(added)
            .concat();

        let paths: Vec<String> = files(show(&patch, cx))
            .into_iter()
            .map(|(path, ..)| path)
            .collect();

        assert_eq!(
            paths,
            ["nix/checks/deny-plannotator.nix", "CLAUDE.md", "flake.nix"]
        );
    }

    #[gpui_kit::test]
    fn files_whose_paths_differ_only_by_doubled_slashes_are_shown_side_by_side_in_tree_order(
        cx: &mut TestAppContext,
    ) {
        let patch = ["a/b.rs", "z.rs", "a//b.rs"].map(added).concat();

        let paths: Vec<String> = files(show(&patch, cx))
            .into_iter()
            .map(|(path, ..)| path)
            .collect();

        assert_eq!(paths, ["a//b.rs", "a/b.rs", "z.rs"]);
    }

    #[gpui_kit::test]
    fn every_file_of_a_repeated_path_is_shown_at_that_paths_place_in_the_tree(
        cx: &mut TestAppContext,
    ) {
        let patch = ["b.rs", "z.rs", "b.rs", "a.rs"].map(added).concat();

        let paths: Vec<String> = files(show(&patch, cx))
            .into_iter()
            .map(|(path, ..)| path)
            .collect();

        assert_eq!(paths, ["a.rs", "b.rs", "b.rs", "z.rs"]);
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
