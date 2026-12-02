use gpui_kit::component::diff::DiffEvent;

#[derive(Debug, Default)]
pub struct LineNumberSelection {
    pressed: bool,
}

impl LineNumberSelection {
    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    pub fn follow(&mut self, event: &DiffEvent) -> bool {
        match event {
            DiffEvent::SelectionStarted(_) => {
                self.pressed = true;
                false
            }
            DiffEvent::SelectionEnded(_) => std::mem::take(&mut self.pressed),
            _ => false,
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

        assert!(!selection.follow(&DiffEvent::SelectionStarted(lines())));
        assert!(selection.is_pressed());
        assert!(!selection.follow(&DiffEvent::SelectionChanged(Some(lines()))));
        assert!(selection.follow(&DiffEvent::SelectionEnded(lines())));
        assert!(!selection.is_pressed());
    }

    #[test]
    fn a_release_finishes_a_press_only_once() {
        let mut selection = LineNumberSelection::default();
        selection.follow(&DiffEvent::SelectionStarted(lines()));
        selection.follow(&DiffEvent::SelectionEnded(lines()));

        assert!(!selection.follow(&DiffEvent::SelectionEnded(lines())));
    }

    #[test]
    fn an_ending_without_a_press_finishes_nothing() {
        let mut selection = LineNumberSelection::default();

        assert!(!selection.follow(&DiffEvent::SelectionEnded(lines())));
    }
}
