use gpui_kit::component::ThemeColor;
use gpui_kit::{App, Hsla};

use crate::ui::find_query::FindQuery;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindDirection {
    Next,
    Previous,
}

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

    pub fn current(&self) -> Option<&Match> {
        self.matches.get(self.current)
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

    pub fn step(&mut self, direction: FindDirection) {
        let total = self.matches.len();
        if total == 0 {
            return;
        }
        self.current = match direction {
            FindDirection::Next => (self.current + 1) % total,
            FindDirection::Previous => (self.current + total - 1) % total,
        };
    }
}

pub trait Findable {
    fn find(&mut self, query: &FindQuery, cx: &mut App);
    fn step(&mut self, direction: FindDirection, cx: &mut App);
    fn clear_matches(&mut self, cx: &mut App);
    fn match_count(&self) -> Option<MatchCount>;
}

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

    fn stepped(total: usize, steps: &[FindDirection]) -> Option<MatchCount> {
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
        use FindDirection::Next;

        assert_eq!(stepped(3, &[Next]).unwrap().current, 1);
        assert_eq!(stepped(3, &[Next, Next, Next]).unwrap().current, 0);
    }

    #[test]
    fn previous_from_the_first_wraps_to_the_last() {
        assert_eq!(stepped(3, &[FindDirection::Previous]).unwrap().current, 2);
    }

    #[test]
    fn next_then_previous_returns_to_where_it_was() {
        use FindDirection::{Next, Previous};

        assert_eq!(stepped(4, &[Next, Next, Previous]).unwrap().current, 1);
    }

    #[test]
    fn nothing_found_has_no_count_and_ignores_steps() {
        let mut found = Matches::<usize>::default();

        found.step(FindDirection::Next);

        assert_eq!(found.count(), None);
        assert_eq!(found.current(), None);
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
