use std::path::{Path, PathBuf};

use gpui_kit::component::diff::{DiffFile, DiffLinePosition, DiffLineRange, DiffSide};
use gpui_kit::component::input::TextareaState;
use gpui_kit::{App, ElementId, Entity, SharedString};
use obelus_protocol::{Annotation, LineRange, Side};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineAnchor {
    shown_as: SharedString,
    file: PathBuf,
    side: Side,
    lines: LineRange,
    quote: String,
}

impl LineAnchor {
    pub fn of(range: &DiffLineRange, file: &DiffFile, quoted_lines: &str) -> Option<Self> {
        if range.side() != range.end_side() {
            return None;
        }
        let side = match range.side() {
            DiffSide::Original => Side::Old,
            DiffSide::Modified => Side::New,
        };
        let (first, last) = (
            range.start().min(range.end()),
            range.start().max(range.end()),
        );
        if quoted_lines.lines().count() != last - first + 1 {
            return None;
        }
        let (first, last) = (u32::try_from(first).ok()?, u32::try_from(last).ok()?);
        Some(Self {
            shown_as: range.path().clone(),
            file: PathBuf::from(path_on(side, file).as_str()),
            side,
            lines: LineRange::try_from([first, last]).ok()?,
            quote: without_final_line_ending(quoted_lines).to_owned(),
        })
    }

    pub fn of_recorded(annotation: &Annotation, files: &[DiffFile]) -> Option<Self> {
        let side = annotation.side?;
        let file = files
            .iter()
            .find(|file| Path::new(path_on(side, file).as_str()) == annotation.file)?;
        Some(Self {
            shown_as: file.path().clone(),
            file: annotation.file.clone(),
            side,
            lines: annotation.lines,
            quote: annotation.quote.clone(),
        })
    }

    pub fn last_line(&self) -> DiffLinePosition {
        let range = self.diff_range();
        DiffLinePosition::new(range.path().clone(), range.side(), range.end())
    }

    pub fn diff_range(&self) -> DiffLineRange {
        let [first, last] = <[u32; 2]>::from(self.lines);
        DiffLineRange::new(
            self.shown_as.clone(),
            self.diff_side(),
            first as usize,
            last as usize,
        )
    }

    fn diff_side(&self) -> DiffSide {
        match self.side {
            Side::Old => DiffSide::Original,
            Side::New => DiffSide::Modified,
        }
    }

    pub fn description(&self) -> SharedString {
        location(&self.file, Some(self.side), self.lines)
    }

    fn annotated(&self, comment: String) -> Annotation {
        Annotation {
            file: self.file.clone(),
            side: Some(self.side),
            lines: self.lines,
            quote: self.quote.clone(),
            comment,
        }
    }
}

fn path_on(side: Side, file: &DiffFile) -> &SharedString {
    let path_on_side = match side {
        Side::Old => file.original_path(),
        Side::New => file.modified_path(),
    };
    path_on_side.unwrap_or(file.path())
}

pub fn recorded_location(annotation: &Annotation) -> SharedString {
    location(&annotation.file, annotation.side, annotation.lines)
}

fn location(file: &Path, side: Option<Side>, lines: LineRange) -> SharedString {
    let side = match side {
        Some(Side::Old) => "old ",
        Some(Side::New) => "new ",
        None => "",
    };
    let lines = match <[u32; 2]>::from(lines) {
        [first, last] if first == last => format!("line {first}"),
        [first, last] => format!("lines {first}–{last}"),
    };
    format!("{} · {side}{lines}", file.display()).into()
}

fn without_final_line_ending(text: &str) -> &str {
    let text = text.strip_suffix('\n').unwrap_or(text);
    text.strip_suffix('\r').unwrap_or(text)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CommentStage {
    Unsaved { last_saved: Option<String> },
    Saved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cancelled {
    Nothing,
    Discard,
    Restore(String),
}

pub struct AnnotationDraft {
    pub id: ElementId,
    pub anchor: LineAnchor,
    pub comment: Entity<TextareaState>,
    stage: CommentStage,
}

impl AnnotationDraft {
    pub fn new(id: ElementId, anchor: LineAnchor, comment: Entity<TextareaState>) -> Self {
        Self {
            id,
            anchor,
            comment,
            stage: CommentStage::Unsaved { last_saved: None },
        }
    }

    pub fn is_saved(&self) -> bool {
        self.stage == CommentStage::Saved
    }

    pub fn text(&self, cx: &App) -> String {
        self.comment.read(cx).value().to_string()
    }

    pub fn is_blank(&self, cx: &App) -> bool {
        self.comment.read(cx).value().trim().is_empty()
    }

    pub fn is_fresh_and_blank(&self, cx: &App) -> bool {
        matches!(self.stage, CommentStage::Unsaved { last_saved: None }) && self.is_blank(cx)
    }

    pub fn holds_unsaved_work(&self, cx: &App) -> bool {
        self.stage != CommentStage::Saved && !self.is_fresh_and_blank(cx)
    }

    pub fn can_save(&self, cx: &App) -> bool {
        self.stage != CommentStage::Saved && !self.is_blank(cx)
    }

    pub fn save(&mut self, cx: &App) -> bool {
        if !self.can_save(cx) {
            return false;
        }
        self.stage = CommentStage::Saved;
        true
    }

    pub fn edit(&mut self, cx: &App) -> bool {
        if self.stage != CommentStage::Saved {
            return false;
        }
        self.stage = CommentStage::Unsaved {
            last_saved: Some(self.text(cx)),
        };
        true
    }

    pub fn cancel(&mut self) -> Cancelled {
        match &self.stage {
            CommentStage::Saved => Cancelled::Nothing,
            CommentStage::Unsaved { last_saved: None } => Cancelled::Discard,
            CommentStage::Unsaved {
                last_saved: Some(saved),
            } => {
                let saved = saved.clone();
                self.stage = CommentStage::Saved;
                Cancelled::Restore(saved)
            }
        }
    }

    pub fn annotation(&self, cx: &App) -> Option<Annotation> {
        (self.stage == CommentStage::Saved).then(|| self.anchor.annotated(self.text(cx)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RENAME: &str = "diff --git a/src/old.rs b/src/new.rs\nsimilarity index 80%\nrename from src/old.rs\nrename to src/new.rs\n--- a/src/old.rs\n+++ b/src/new.rs\n@@ -1,6 +1,6 @@\n a\n b\n c\n-d\n+D\n e\n f\n";

    fn renamed_file() -> DiffFile {
        DiffFile::parse(RENAME).unwrap().remove(0)
    }

    fn lines(first: u32, last: u32) -> LineRange {
        LineRange::try_from([first, last]).unwrap()
    }

    #[test]
    fn a_range_on_the_new_side_anchors_the_new_path_its_lines_and_quote() {
        let range = DiffLineRange::new("src/new.rs", DiffSide::Modified, 4, 6);

        let anchor = LineAnchor::of(&range, &renamed_file(), "D\ne\nf\n").unwrap();

        assert_eq!(
            anchor.annotated("why".to_owned()),
            Annotation {
                file: PathBuf::from("src/new.rs"),
                side: Some(Side::New),
                lines: lines(4, 6),
                quote: "D\ne\nf".to_owned(),
                comment: "why".to_owned(),
            }
        );
        assert_eq!(
            anchor.last_line(),
            DiffLinePosition::new("src/new.rs", DiffSide::Modified, 6)
        );
        assert_eq!(
            anchor.diff_range(),
            DiffLineRange::new("src/new.rs", DiffSide::Modified, 4, 6)
        );
        assert_eq!(anchor.description(), "src/new.rs · new lines 4–6");
    }

    #[test]
    fn a_range_on_the_old_side_of_a_renamed_file_anchors_the_old_path() {
        let range = DiffLineRange::new("src/new.rs", DiffSide::Original, 4, 4);

        let anchor = LineAnchor::of(&range, &renamed_file(), "d\r\n").unwrap();

        assert_eq!(
            anchor.annotated("gone".to_owned()),
            Annotation {
                file: PathBuf::from("src/old.rs"),
                side: Some(Side::Old),
                lines: lines(4, 4),
                quote: "d".to_owned(),
                comment: "gone".to_owned(),
            }
        );
        assert_eq!(
            anchor.last_line(),
            DiffLinePosition::new("src/new.rs", DiffSide::Original, 4)
        );
        assert_eq!(
            anchor.diff_range(),
            DiffLineRange::new("src/new.rs", DiffSide::Original, 4, 4)
        );
        assert_eq!(anchor.description(), "src/old.rs · old line 4");
    }

    #[test]
    fn only_the_final_line_ending_is_left_out_of_the_quote() {
        let range = DiffLineRange::new("src/new.rs", DiffSide::Modified, 1, 2);

        let anchor = LineAnchor::of(&range, &renamed_file(), "a\n\n").unwrap();

        assert_eq!(anchor.annotated(String::new()).quote, "a\n");
    }

    #[test]
    fn a_quote_that_does_not_cover_every_line_of_the_range_anchors_nothing() {
        let range = DiffLineRange::new("src/new.rs", DiffSide::Modified, 1, 30);

        assert_eq!(
            LineAnchor::of(&range, &renamed_file(), "a\nb\nc\nD\ne\nf\n"),
            None
        );
    }

    #[test]
    fn a_recorded_annotation_anchors_where_the_range_it_came_from_did() {
        let files = [renamed_file()];
        for (range, quoted) in [
            (
                DiffLineRange::new("src/new.rs", DiffSide::Modified, 4, 6),
                "D\ne\nf\n",
            ),
            (
                DiffLineRange::new("src/new.rs", DiffSide::Original, 4, 4),
                "d\n",
            ),
        ] {
            let anchor = LineAnchor::of(&range, &files[0], quoted).unwrap();

            let recorded = anchor.annotated("why".to_owned());

            assert_eq!(LineAnchor::of_recorded(&recorded, &files), Some(anchor));
        }
    }

    #[test]
    fn a_recorded_annotation_on_a_file_the_patch_does_not_touch_anchors_nothing() {
        let annotation = Annotation {
            file: PathBuf::from("src/elsewhere.rs"),
            side: Some(Side::New),
            lines: lines(1, 1),
            quote: "a".to_owned(),
            comment: "lost".to_owned(),
        };

        assert_eq!(
            LineAnchor::of_recorded(&annotation, &[renamed_file()]),
            None
        );
    }

    #[test]
    fn a_recorded_annotation_without_a_side_anchors_nothing_in_a_diff() {
        let annotation = Annotation {
            file: PathBuf::from("src/new.rs"),
            side: None,
            lines: lines(1, 1),
            quote: "a".to_owned(),
            comment: "doc comment".to_owned(),
        };

        assert_eq!(
            LineAnchor::of_recorded(&annotation, &[renamed_file()]),
            None
        );
    }

    #[test]
    fn a_recorded_annotation_without_a_side_is_located_by_its_file_and_lines() {
        let annotation = Annotation {
            file: PathBuf::from("/repo/doc.md"),
            side: None,
            lines: lines(3, 5),
            quote: "a".to_owned(),
            comment: "why".to_owned(),
        };

        assert_eq!(recorded_location(&annotation), "/repo/doc.md · lines 3–5");
    }

    #[test]
    fn a_range_crossing_from_one_side_to_the_other_anchors_nothing() {
        let range = DiffLineRange::new("src/new.rs", DiffSide::Original, 4, 4)
            .with_end_side(DiffSide::Modified);

        assert_eq!(LineAnchor::of(&range, &renamed_file(), "d\nD\n"), None);
    }
}
