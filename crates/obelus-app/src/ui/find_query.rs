use std::ops::Range;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MatchCase {
    #[default]
    Ignore,
    Exact,
}

impl MatchCase {
    fn same(self, text: char, query: char) -> bool {
        text == query
            || match self {
                Self::Ignore => text.to_lowercase().eq(query.to_lowercase()),
                Self::Exact => false,
            }
    }
}

pub struct FindQuery {
    chars: Vec<char>,
    case: MatchCase,
}

impl FindQuery {
    pub fn new(text: &str, case: MatchCase) -> Self {
        Self {
            chars: text.chars().collect(),
            case,
        }
    }

    pub fn matches_in(&self, text: &str) -> Vec<Range<usize>> {
        let mut found = Vec::new();
        if self.chars.is_empty() {
            return found;
        }
        let mut from = 0;
        while let Some(next_char) = text[from..].chars().next() {
            match self.match_length_at(&text[from..]) {
                Some(length) => {
                    found.push(from..from + length);
                    from += length;
                }
                None => from += next_char.len_utf8(),
            }
        }
        found
    }

    fn match_length_at(&self, rest: &str) -> Option<usize> {
        let mut chars = rest.char_indices();
        for &query in &self.chars {
            let (_, text) = chars.next()?;
            if !self.case.same(text, query) {
                return None;
            }
        }
        Some(chars.next().map_or(rest.len(), |(end, _)| end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(query: &str, case: MatchCase, text: &str) -> Vec<Range<usize>> {
        FindQuery::new(query, case).matches_in(text)
    }

    #[test]
    fn an_empty_query_matches_nothing() {
        assert!(found("", MatchCase::Ignore, "anything").is_empty());
    }

    #[test]
    fn every_occurrence_is_found_in_order() {
        assert_eq!(
            found("ab", MatchCase::Ignore, "ab cab abc"),
            [0..2, 4..6, 7..9]
        );
    }

    #[test]
    fn ignoring_case_matches_either_case() {
        assert_eq!(
            found("Bind", MatchCase::Ignore, "bind BIND Bind"),
            [0..4, 5..9, 10..14]
        );
    }

    #[test]
    fn exact_case_matches_only_the_same_case() {
        assert_eq!(
            found("Bind", MatchCase::Exact, "bind BIND Bind"),
            vec![(10..14)]
        );
    }

    #[test]
    fn matches_do_not_overlap() {
        assert_eq!(found("aa", MatchCase::Ignore, "aaaa a"), [0..2, 2..4]);
    }

    #[test]
    fn ranges_are_byte_offsets_of_the_text_searched() {
        let text = "naïve Ünïcode ünïcode";

        let ranges = found("ünï", MatchCase::Ignore, text);

        assert_eq!(
            ranges
                .iter()
                .map(|range| &text[range.clone()])
                .collect::<Vec<_>>(),
            ["Ünï", "ünï"]
        );
    }

    #[test]
    fn a_query_longer_than_the_text_matches_nothing() {
        assert!(found("socket", MatchCase::Ignore, "sock").is_empty());
    }
}
