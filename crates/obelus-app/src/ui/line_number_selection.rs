use gpui_kit::component::diff::{DiffEvent, DiffLineRange};

#[derive(Debug, Default)]
pub struct LineNumberSelection {
    pressed: bool,
}

#[derive(Debug, PartialEq)]
pub enum SelectionEnd<'a> {
    LineNumberDrag,
    Unpressed(&'a DiffLineRange),
}

impl LineNumberSelection {
    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    pub fn follow<'a>(&mut self, event: &'a DiffEvent) -> Option<SelectionEnd<'a>> {
        match event {
            DiffEvent::SelectionStarted(_) => {
                self.pressed = true;
                None
            }
            DiffEvent::SelectionEnded(selected) => Some(if std::mem::take(&mut self.pressed) {
                SelectionEnd::LineNumberDrag
            } else {
                SelectionEnd::Unpressed(selected)
            }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::diff::{DiffLineRange, DiffSide};

    use super::*;

    fn lines() -> DiffLineRange {
        DiffLineRange::new("src/socket.rs", DiffSide::Modified, 4, 6)
    }

    #[test]
    fn a_press_on_a_line_number_finishes_when_released() {
        let mut selection = LineNumberSelection::default();

        assert_eq!(
            selection.follow(&DiffEvent::SelectionStarted(lines())),
            None
        );
        assert!(selection.is_pressed());
        assert_eq!(
            selection.follow(&DiffEvent::SelectionChanged(Some(lines()))),
            None
        );
        assert_eq!(
            selection.follow(&DiffEvent::SelectionEnded(lines())),
            Some(SelectionEnd::LineNumberDrag)
        );
        assert!(!selection.is_pressed());
    }

    #[test]
    fn a_second_release_is_not_a_line_number_drag() {
        let mut selection = LineNumberSelection::default();
        selection.follow(&DiffEvent::SelectionStarted(lines()));
        selection.follow(&DiffEvent::SelectionEnded(lines()));

        let ended = DiffEvent::SelectionEnded(lines());
        assert_eq!(
            selection.follow(&ended),
            Some(SelectionEnd::Unpressed(&lines()))
        );
    }

    #[test]
    fn an_ending_without_a_press_is_unpressed() {
        let mut selection = LineNumberSelection::default();
        let ended = DiffEvent::SelectionEnded(lines());

        assert_eq!(
            selection.follow(&ended),
            Some(SelectionEnd::Unpressed(&lines()))
        );
    }
}
