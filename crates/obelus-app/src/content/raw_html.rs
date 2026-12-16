const COMMENT_OPEN: &str = "<!--";
const COMMENT_CLOSE: &str = "-->";
const ABRUPT_COMMENT_ENDS: [&str; 2] = [">", "->"];
const ELEMENTS_NEVER_DRAWN: [&str; 2] = ["script", "style"];

pub(super) fn text_of_raw_html(html: &str) -> String {
    let mut text = String::new();
    let mut rest = html;
    while let Some(start) = tag_start(rest) {
        text.push_str(&rest[..start]);
        let Some(after) = after_markup(&rest[start..]) else {
            rest = "";
            break;
        };
        rest = after;
    }
    text.push_str(rest);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tag_start(html: &str) -> Option<usize> {
    html.match_indices('<')
        .map(|(start, _)| start)
        .find(|&start| opens_a_tag(&html[start + 1..]))
}

fn opens_a_tag(after_bracket: &str) -> bool {
    after_bracket
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || matches!(first, '/' | '!' | '?'))
}

fn after_markup(markup: &str) -> Option<&str> {
    if let Some(comment) = markup.strip_prefix(COMMENT_OPEN) {
        return after_comment(comment);
    }
    let after = after_tag(markup)?;
    match ELEMENTS_NEVER_DRAWN
        .into_iter()
        .find(|name| opening_tag_name(markup).eq_ignore_ascii_case(name))
    {
        Some(name) => after_closing_tag(after, name),
        None => Some(after),
    }
}

fn after_comment(comment: &str) -> Option<&str> {
    if let Some(abrupt) = ABRUPT_COMMENT_ENDS
        .into_iter()
        .find(|end| comment.starts_with(end))
    {
        return Some(&comment[abrupt.len()..]);
    }
    let end = comment.find(COMMENT_CLOSE)? + COMMENT_CLOSE.len();
    Some(&comment[end..])
}

fn after_tag(tag: &str) -> Option<&str> {
    let mut quote = None;
    for (offset, character) in tag.char_indices().skip(1) {
        match (quote, character) {
            (None, '"' | '\'') => quote = Some(character),
            (Some(open), _) if open == character => quote = None,
            (None, '>') => return Some(&tag[offset + 1..]),
            _ => {}
        }
    }
    None
}

fn opening_tag_name(tag: &str) -> &str {
    let name = &tag[1..];
    let length = name
        .find(|character: char| !character.is_ascii_alphanumeric())
        .unwrap_or(name.len());
    &name[..length]
}

fn after_closing_tag<'a>(html: &'a str, name: &str) -> Option<&'a str> {
    let closing = format!("</{name}");
    let start = html.to_ascii_lowercase().find(&closing)?;
    after_tag(&html[start..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_html_reads_as_its_text_without_tags() {
        assert_eq!(
            text_of_raw_html("<div align=\"center\">\n  <b>Obelus</b> queue\n</div>"),
            "Obelus queue"
        );
    }

    #[test]
    fn an_inline_tag_does_not_split_the_word_it_closes() {
        assert_eq!(
            text_of_raw_html("<p>Then <b>review</b>.</p>"),
            "Then review."
        );
    }

    #[test]
    fn a_lone_tag_reads_as_nothing() {
        assert_eq!(text_of_raw_html("<br/>"), "");
        assert_eq!(text_of_raw_html("</span>"), "");
    }

    #[test]
    fn a_comment_reads_as_nothing_even_holding_a_closing_bracket() {
        assert_eq!(text_of_raw_html("<p>kept</p><!-- a > b -->"), "kept");
    }

    #[test]
    fn an_abruptly_closed_comment_reads_as_nothing_and_keeps_what_follows() {
        assert_eq!(text_of_raw_html("<p>a</p><!--> b"), "a b");
        assert_eq!(text_of_raw_html("<p>a</p><!---> b"), "a b");
    }

    #[test]
    fn a_closing_bracket_inside_a_quoted_attribute_stays_in_the_tag() {
        assert_eq!(
            text_of_raw_html("<a title=\"a > b\">x</a> <i class='c>d'>y</i>"),
            "x y"
        );
    }

    #[test]
    fn a_style_or_script_body_is_never_read() {
        assert_eq!(
            text_of_raw_html("<STYLE>.x { color: red }</style>kept<script>if (a<b) go()</SCRIPT >"),
            "kept"
        );
    }

    #[test]
    fn a_bracket_not_opening_a_tag_is_text() {
        assert_eq!(text_of_raw_html("<p>a < b</p>"), "a < b");
    }

    #[test]
    fn a_bracket_straight_before_a_letter_opens_a_tag() {
        assert_eq!(text_of_raw_html("<p>a<b</p>"), "a");
    }

    #[test]
    fn an_unterminated_tag_drops_the_rest() {
        assert_eq!(text_of_raw_html("<p>kept</p><img src=\"x"), "kept");
        assert_eq!(text_of_raw_html("<style>never closed"), "");
    }
}
