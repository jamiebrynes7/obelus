use gpui_kit::component::ThemeColor;
use gpui_kit::{App, Hsla};

use crate::ui::find_query::FindQuery;
use crate::ui::step_direction::StepDirection;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchCount {
    pub current: usize,
    pub total: usize,
}

impl MatchCount {
    pub fn label(found: Option<Self>) -> String {
        match found {
            Some(Self { current, total }) => format!("{} of {total}", current + 1),
            None => "No matches".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stepped {
    pub from: usize,
    pub to: usize,
}

impl Stepped {
    pub fn touched(self) -> impl Iterator<Item = usize> {
        std::iter::once(self.from).chain((self.to != self.from).then_some(self.to))
    }
}

pub struct Matches<Match> {
    matches: Vec<Match>,
    current: usize,
}

impl<Match> Default for Matches<Match> {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl<Match> Matches<Match> {
    pub fn new(matches: Vec<Match>) -> Self {
        Self {
            matches,
            current: 0,
        }
    }

    pub fn refound(&self, matches: Vec<Match>) -> Self
    where
        Match: PartialEq,
    {
        let current = self
            .current()
            .and_then(|current| matches.iter().position(|found| found == current))
            .unwrap_or(0);
        Self { matches, current }
    }

    pub fn current(&self) -> Option<&Match> {
        self.matches.get(self.current)
    }

    pub fn get(&self, index: usize) -> Option<&Match> {
        self.matches.get(index)
    }

    pub fn restyle(&mut self, index: usize, style: impl FnOnce(&mut Match, bool)) {
        let is_current = self.is_current(index);
        if let Some(found) = self.matches.get_mut(index) {
            style(found, is_current);
        }
    }

    pub fn is_current(&self, index: usize) -> bool {
        index == self.current
    }

    pub fn iter(&self) -> impl Iterator<Item = &Match> {
        self.matches.iter()
    }

    pub fn count(&self) -> Option<MatchCount> {
        (!self.matches.is_empty()).then_some(MatchCount {
            current: self.current,
            total: self.matches.len(),
        })
    }

    pub fn step(&mut self, direction: StepDirection) -> Option<Stepped> {
        let total = self.matches.len();
        if total == 0 {
            return None;
        }
        let from = self.current;
        self.current = match direction {
            StepDirection::Next => (from + 1) % total,
            StepDirection::Previous => (from + total - 1) % total,
        };
        Some(Stepped {
            from,
            to: self.current,
        })
    }
}

pub trait Findable {
    fn find(&mut self, query: &FindQuery, cx: &mut App);
    fn step(&mut self, direction: StepDirection, cx: &mut App);
    fn clear_matches(&mut self, cx: &mut App);
    fn recolor(&mut self, cx: &mut App);
    fn match_count(&self) -> Option<MatchCount>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MatchColors {
    current: Hsla,
    other: Hsla,
}

impl MatchColors {
    pub fn of(theme: &ThemeColor) -> Self {
        Self {
            current: theme.warning.opacity(0.75),
            other: theme.warning.opacity(0.3),
        }
    }

    pub fn background(&self, is_current: bool) -> Hsla {
        if is_current { self.current } else { self.other }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stepped(total: usize, steps: &[StepDirection]) -> Option<MatchCount> {
        let mut found = Matches::new((0..total).collect());
        for &direction in steps {
            found.step(direction);
        }
        found.count()
    }

    #[test]
    fn the_first_match_is_current_once_found() {
        assert_eq!(
            stepped(3, &[]),
            Some(MatchCount {
                current: 0,
                total: 3
            })
        );
    }

    #[test]
    fn next_moves_forward_and_wraps_to_the_first() {
        use StepDirection::Next;

        assert_eq!(stepped(3, &[Next]).unwrap().current, 1);
        assert_eq!(stepped(3, &[Next, Next, Next]).unwrap().current, 0);
    }

    #[test]
    fn previous_from_the_first_wraps_to_the_last() {
        assert_eq!(stepped(3, &[StepDirection::Previous]).unwrap().current, 2);
    }

    #[test]
    fn next_then_previous_returns_to_where_it_was() {
        use StepDirection::{Next, Previous};

        assert_eq!(stepped(4, &[Next, Next, Previous]).unwrap().current, 1);
    }

    #[test]
    fn nothing_found_has_no_count_and_ignores_steps() {
        let mut found = Matches::<usize>::default();

        assert_eq!(found.step(StepDirection::Next), None);
        assert_eq!(found.count(), None);
        assert_eq!(found.current(), None);
    }

    #[test]
    fn a_step_reports_the_match_it_left_and_the_one_it_reached() {
        let mut found = Matches::new((0..3).collect::<Vec<usize>>());

        assert_eq!(
            found.step(StepDirection::Previous),
            Some(Stepped { from: 0, to: 2 })
        );
        assert_eq!(
            found.step(StepDirection::Next),
            Some(Stepped { from: 2, to: 0 })
        );
    }

    #[test]
    fn a_step_touches_both_matches_it_moved_between_once_each() {
        let across = Stepped { from: 1, to: 2 };
        let in_place = Stepped { from: 0, to: 0 };

        assert_eq!(across.touched().collect::<Vec<_>>(), [1, 2]);
        assert_eq!(in_place.touched().collect::<Vec<_>>(), [0]);
    }

    #[test]
    fn refinding_keeps_the_current_match_where_it_is_still_found() {
        let mut found = Matches::new(vec!['a', 'b', 'c']);
        found.step(StepDirection::Next);

        let refound = found.refound(vec!['x', 'a', 'b', 'c']);

        assert_eq!(refound.current(), Some(&'b'));
    }

    #[test]
    fn refinding_starts_over_once_the_current_match_is_gone() {
        let mut found = Matches::new(vec!['a', 'b']);
        found.step(StepDirection::Next);

        let refound = found.refound(vec!['a', 'c']);

        assert_eq!(refound.current(), Some(&'a'));
    }

    #[test]
    fn the_count_reads_one_based() {
        assert_eq!(
            MatchCount::label(Some(MatchCount {
                current: 1,
                total: 12
            })),
            "2 of 12"
        );
        assert_eq!(MatchCount::label(None), "No matches");
    }
}
