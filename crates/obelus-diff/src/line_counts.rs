use std::ops::Range;

use gpui_kit::HighlightStyle;
use gpui_kit::component::ThemeColor;

use crate::DiffSide;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineCountRuns {
    pub additions: Range<usize>,
    pub deletions: Range<usize>,
}

impl LineCountRuns {
    pub fn append(text: &mut String, additions: usize, deletions: usize) -> Self {
        let additions = appended(text, '+', additions);
        text.push(' ');
        let deletions = appended(text, '−', deletions);
        Self {
            additions,
            deletions,
        }
    }

    pub fn highlights(&self, theme: &ThemeColor) -> Vec<(Range<usize>, HighlightStyle)> {
        let colored = |side: DiffSide| HighlightStyle {
            color: Some(side.change_color(theme)),
            ..HighlightStyle::default()
        };
        vec![
            (self.additions.clone(), colored(DiffSide::Modified)),
            (self.deletions.clone(), colored(DiffSide::Original)),
        ]
    }
}

fn appended(text: &mut String, sign: char, count: usize) -> Range<usize> {
    let start = text.len();
    text.push(sign);
    text.push_str(&count.to_string());
    start..text.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_follow_the_text_so_far_each_in_its_own_run() {
        let mut text = "Review · ".to_owned();
        let runs = LineCountRuns::append(&mut text, 12, 4);
        assert_eq!(text, "Review · +12 −4");
        assert_eq!(&text[runs.additions], "+12");
        assert_eq!(&text[runs.deletions], "−4");
    }
}
