use std::ops::Range;

use gpui_kit::component::ThemeColor;
use gpui_kit::{HighlightStyle, StyledText};
use obelus_diff::LineCountRuns;
use obelus_protocol::DiffStat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineCounts {
    additions: usize,
    deletions: usize,
}

impl From<DiffStat> for LineCounts {
    fn from(stat: DiffStat) -> Self {
        let count = |lines: u32| usize::try_from(lines).expect("a u32 line count fits a usize");
        Self {
            additions: count(stat.additions),
            deletions: count(stat.deletions),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct CountedLabel {
    text: String,
    counts: Option<LineCountRuns>,
}

impl CountedLabel {
    pub fn plain(text: String) -> Self {
        Self { text, counts: None }
    }

    pub fn ending_in(lead: String, counts: LineCounts) -> Self {
        let mut text = lead;
        let runs = LineCountRuns::append(&mut text, counts.additions, counts.deletions);
        Self {
            text,
            counts: Some(runs),
        }
    }

    #[cfg(test)]
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn styled(self, theme: &ThemeColor) -> StyledText {
        let highlights = self.highlights(theme);
        StyledText::new(self.text).with_highlights(highlights)
    }

    fn highlights(&self, theme: &ThemeColor) -> Vec<(Range<usize>, HighlightStyle)> {
        self.counts
            .as_ref()
            .map_or_else(Vec::new, |counts| counts.highlights(theme))
    }
}

#[cfg(test)]
mod tests {
    use obelus_diff::DiffSide;

    use super::*;

    fn runs(label: &CountedLabel) -> Option<(&str, &str)> {
        label.counts.as_ref().map(|counts| {
            (
                &label.text[counts.additions.clone()],
                &label.text[counts.deletions.clone()],
            )
        })
    }

    #[test]
    fn counts_follow_the_lead_with_each_count_in_its_own_run() {
        let label = CountedLabel::ending_in(
            "Review · 3 files · ".to_owned(),
            LineCounts {
                additions: 12,
                deletions: 4,
            },
        );

        assert_eq!(label.text(), "Review · 3 files · +12 −4");
        assert_eq!(runs(&label), Some(("+12", "−4")));
    }

    #[test]
    fn counts_after_an_empty_lead_are_the_whole_label() {
        let label = CountedLabel::ending_in(
            String::new(),
            LineCounts {
                additions: 0,
                deletions: 107,
            },
        );

        assert_eq!(label.text(), "+0 −107");
        assert_eq!(runs(&label), Some(("+0", "−107")));
    }

    #[test]
    fn a_plain_label_has_no_count_runs() {
        let label = CountedLabel::plain("Annotate · doc.md".to_owned());

        assert_eq!(label.text(), "Annotate · doc.md");
        assert_eq!(runs(&label), None);
    }

    #[test]
    fn additions_take_the_added_colour_and_deletions_the_removed_colour() {
        let theme = ThemeColor::light();
        let label = CountedLabel::ending_in(
            String::new(),
            LineCounts {
                additions: 3,
                deletions: 1,
            },
        );

        let colours: Vec<_> = label
            .highlights(&theme)
            .into_iter()
            .map(|(run, style)| (&label.text[run], style.color))
            .collect();

        assert_eq!(
            colours,
            [
                ("+3", Some(DiffSide::Modified.change_color(&theme))),
                ("−1", Some(DiffSide::Original.change_color(&theme))),
            ]
        );
        assert_ne!(
            DiffSide::Modified.change_color(&theme),
            DiffSide::Original.change_color(&theme)
        );
    }

    #[test]
    fn a_plain_label_has_no_highlights() {
        let label = CountedLabel::plain("Review".to_owned());

        assert!(label.highlights(&ThemeColor::light()).is_empty());
    }
}
