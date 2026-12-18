use markdown::mdast::Node;
use markdown::{Constructs, ParseOptions, to_mdast};

pub fn parsed_document(source: &str) -> Node {
    let options = ParseOptions {
        constructs: Constructs {
            frontmatter: true,
            ..Constructs::gfm()
        },
        ..ParseOptions::gfm()
    };
    to_mdast(source, &options).expect("markdown without MDX extensions always parses")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_opening_with_a_fenced_yaml_block_parses_it_as_front_matter() {
        let root = parsed_document("---\nDate: 2026-12-18\n---\n\n# Title\n");

        let children = root.children().expect("the root has children");
        assert!(matches!(&children[0], Node::Yaml(yaml) if yaml.value == "Date: 2026-12-18"));
        assert!(matches!(&children[1], Node::Heading(_)));
    }
}
