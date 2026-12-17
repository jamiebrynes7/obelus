use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineCountRuns {
    pub additions: Range<usize>,
    pub deletions: Range<usize>,
}

pub fn append_line_counts(text: &mut String, additions: usize, deletions: usize) -> LineCountRuns {
    let additions = appended(text, '+', additions);
    text.push(' ');
    let deletions = appended(text, '−', deletions);
    LineCountRuns {
        additions,
        deletions,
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
        let runs = append_line_counts(&mut text, 12, 4);
        assert_eq!(text, "Review · +12 −4");
        assert_eq!(&text[runs.additions], "+12");
        assert_eq!(&text[runs.deletions], "−4");
    }
}
