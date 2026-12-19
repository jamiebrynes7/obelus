use obelus_diff::{DiffEvent, DiffLineRange};

#[derive(Debug, Default)]
pub struct LineNumberPress {
    pressed: bool,
}

#[derive(Debug, PartialEq)]
pub enum LineSelectionEnding<'a> {
    LineNumberDrag,
    Unpressed(&'a DiffLineRange),
}

impl LineNumberPress {
    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    pub fn follow<'a>(&mut self, event: &'a DiffEvent) -> Option<LineSelectionEnding<'a>> {
        match event {
            DiffEvent::LineSelectionStarted(_) => {
                self.pressed = true;
                None
            }
            DiffEvent::LineSelectionEnded(selected) => Some(if std::mem::take(&mut self.pressed) {
                LineSelectionEnding::LineNumberDrag
            } else {
                LineSelectionEnding::Unpressed(selected)
            }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use obelus_diff::{DiffLineRange, DiffSide};

    use super::*;

    fn lines() -> DiffLineRange {
        DiffLineRange::new("src/socket.rs", DiffSide::Modified, 4, 6)
    }

    #[test]
    fn a_press_on_a_line_number_finishes_when_released() {
        let mut press = LineNumberPress::default();

        assert_eq!(
            press.follow(&DiffEvent::LineSelectionStarted(lines())),
            None
        );
        assert!(press.is_pressed());
        assert_eq!(
            press.follow(&DiffEvent::LineSelectionChanged(Some(lines()))),
            None
        );
        assert_eq!(
            press.follow(&DiffEvent::LineSelectionEnded(lines())),
            Some(LineSelectionEnding::LineNumberDrag)
        );
        assert!(!press.is_pressed());
    }

    #[test]
    fn a_second_release_is_not_a_line_number_drag() {
        let mut press = LineNumberPress::default();
        press.follow(&DiffEvent::LineSelectionStarted(lines()));
        press.follow(&DiffEvent::LineSelectionEnded(lines()));

        let ended = DiffEvent::LineSelectionEnded(lines());
        assert_eq!(
            press.follow(&ended),
            Some(LineSelectionEnding::Unpressed(&lines()))
        );
    }

    #[test]
    fn an_ending_without_a_press_is_unpressed() {
        let mut press = LineNumberPress::default();
        let ended = DiffEvent::LineSelectionEnded(lines());

        assert_eq!(
            press.follow(&ended),
            Some(LineSelectionEnding::Unpressed(&lines()))
        );
    }
}
