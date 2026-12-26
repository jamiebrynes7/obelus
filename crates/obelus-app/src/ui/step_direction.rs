#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepDirection {
    Next,
    Previous,
}

impl StepDirection {
    pub fn find_from<T>(
        self,
        from: usize,
        count: usize,
        open: impl FnMut(usize) -> Option<T>,
    ) -> Option<T> {
        match self {
            Self::Previous => (0..from).rev().find_map(open),
            Self::Next => (from + 1..count).find_map(open),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stepped(from: usize, direction: StepDirection, unopenable: &[usize]) -> Option<usize> {
        direction.find_from(from, 4, |position| {
            (!unopenable.contains(&position)).then_some(position)
        })
    }

    #[test]
    fn a_step_opens_the_nearest_image_that_opens_and_stops_at_either_end() {
        assert_eq!(stepped(1, StepDirection::Next, &[]), Some(2));
        assert_eq!(stepped(1, StepDirection::Previous, &[]), Some(0));
        assert_eq!(stepped(0, StepDirection::Next, &[1, 2]), Some(3));
        assert_eq!(stepped(3, StepDirection::Previous, &[2, 1]), Some(0));
        assert_eq!(stepped(3, StepDirection::Next, &[]), None);
        assert_eq!(stepped(0, StepDirection::Previous, &[]), None);
        assert_eq!(stepped(1, StepDirection::Next, &[2, 3]), None);
    }
}
