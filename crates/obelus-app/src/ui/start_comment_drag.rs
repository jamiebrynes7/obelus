use gpui_kit::component::diff::{DiffLinePosition, DiffLineRange};

#[derive(Debug, Default)]
pub struct StartCommentDrag {
    selecting_from: Option<DiffLinePosition>,
}

impl StartCommentDrag {
    pub fn start(&mut self, line: &DiffLinePosition) -> DiffLineRange {
        self.selecting_from = Some(line.clone());
        just(line)
    }

    pub fn extend_to(&mut self, line: &DiffLinePosition) -> Option<DiffLineRange> {
        let from = self.selecting_from.as_ref()?;
        if from.path() != line.path() {
            return Some(self.start(line));
        }
        Some(
            DiffLineRange::new(from.path().clone(), from.side(), from.line(), line.line())
                .with_end_side(line.side()),
        )
    }

    pub fn finish(&mut self) -> bool {
        self.selecting_from.take().is_some()
    }

    pub fn abandon(&mut self) {
        self.selecting_from = None;
    }
}

fn just(line: &DiffLinePosition) -> DiffLineRange {
    DiffLineRange::new(line.path().clone(), line.side(), line.line(), line.line())
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::diff::DiffSide;

    use super::*;

    fn new_line(line: usize) -> DiffLinePosition {
        DiffLinePosition::new("src/socket.rs", DiffSide::Modified, line)
    }

    fn new_lines(from: usize, to: usize) -> DiffLineRange {
        DiffLineRange::new("src/socket.rs", DiffSide::Modified, from, to)
    }

    #[test]
    fn starting_selects_the_line_alone() {
        let mut selection = StartCommentDrag::default();

        assert_eq!(selection.start(&new_line(4)), new_lines(4, 4));
        assert_eq!(selection.extend_to(&new_line(4)), Some(new_lines(4, 4)));
    }

    #[test]
    fn extending_selects_from_the_start_to_the_line_in_either_direction() {
        let mut selection = StartCommentDrag::default();
        selection.start(&new_line(4));

        assert_eq!(selection.extend_to(&new_line(7)), Some(new_lines(4, 7)));
        assert_eq!(selection.extend_to(&new_line(2)), Some(new_lines(4, 2)));
    }

    #[test]
    fn extending_without_a_start_selects_nothing() {
        let mut selection = StartCommentDrag::default();

        assert_eq!(selection.extend_to(&new_line(7)), None);
    }

    #[test]
    fn extending_onto_the_other_side_ends_the_range_there() {
        let mut selection = StartCommentDrag::default();
        selection.start(&new_line(4));
        let old_line = DiffLinePosition::new("src/socket.rs", DiffSide::Original, 5);

        assert_eq!(
            selection.extend_to(&old_line),
            Some(new_lines(4, 5).with_end_side(DiffSide::Original))
        );
    }

    #[test]
    fn extending_into_another_file_starts_again_there() {
        let mut selection = StartCommentDrag::default();
        selection.start(&new_line(4));
        let other = DiffLinePosition::new("src/other.rs", DiffSide::Modified, 2);

        assert_eq!(
            selection.extend_to(&other),
            Some(DiffLineRange::new("src/other.rs", DiffSide::Modified, 2, 2))
        );
    }

    #[test]
    fn finishing_ends_the_selection_once() {
        let mut selection = StartCommentDrag::default();
        selection.start(&new_line(4));

        assert!(selection.finish());
        assert!(!selection.finish());
        assert_eq!(selection.extend_to(&new_line(5)), None);
    }

    #[test]
    fn abandoning_leaves_nothing_to_finish() {
        let mut selection = StartCommentDrag::default();
        selection.start(&new_line(4));
        selection.abandon();

        assert!(!selection.finish());
        assert_eq!(selection.extend_to(&new_line(5)), None);
    }
}
