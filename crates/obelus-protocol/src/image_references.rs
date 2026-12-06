use std::collections::{HashMap, HashSet};

use markdown::mdast::Node;
use markdown::{ParseOptions, to_mdast};

pub fn local_image_references(markdown: &str) -> Vec<String> {
    let root = to_mdast(markdown, &ParseOptions::gfm())
        .expect("markdown without MDX extensions always parses");
    let definitions = ImageDefinitions::of(&root);
    let mut references = Vec::new();
    collect_image_destinations(&root, &definitions, &mut references);
    let mut seen = HashSet::new();
    references
        .into_iter()
        .filter(|reference| !is_remote_image_reference(reference))
        .filter(|reference| seen.insert(reference.clone()))
        .collect()
}

pub struct ImageDefinitions<'a>(HashMap<&'a str, &'a str>);

impl<'a> ImageDefinitions<'a> {
    pub fn of(root: &'a Node) -> Self {
        let mut definitions = HashMap::new();
        collect_definitions(root, &mut definitions);
        Self(definitions)
    }

    pub fn destination_of(&self, image: &'a Node) -> Option<&'a str> {
        match image {
            Node::Image(image) => Some(image.url.as_str()),
            Node::ImageReference(reference) => self.0.get(reference.identifier.as_str()).copied(),
            _ => None,
        }
    }
}

fn collect_definitions<'a>(node: &'a Node, definitions: &mut HashMap<&'a str, &'a str>) {
    if let Node::Definition(definition) = node {
        definitions
            .entry(definition.identifier.as_str())
            .or_insert(definition.url.as_str());
    }
    for child in node.children().into_iter().flatten() {
        collect_definitions(child, definitions);
    }
}

fn collect_image_destinations<'a>(
    node: &'a Node,
    definitions: &ImageDefinitions<'a>,
    references: &mut Vec<String>,
) {
    if let Some(destination) = definitions.destination_of(node) {
        references.push(destination.to_owned());
    }
    for child in node.children().into_iter().flatten() {
        collect_image_destinations(child, definitions, references);
    }
}

pub fn is_remote_image_reference(reference: &str) -> bool {
    reference.starts_with("//") || has_url_scheme(reference)
}

fn has_url_scheme(reference: &str) -> bool {
    let Some((scheme, _)) = reference.split_once(':') else {
        return false;
    };
    let mut characters = scheme.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && characters.all(|rest| rest.is_ascii_alphanumeric() || matches!(rest, '+' | '-' | '.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_inline_and_reference_style_images_in_document_order() {
        let markdown = "\
![first](a.png)

Some ![inline](dir/b.png) text, and ![by reference][shot].

| cell |
| --- |
| ![in a table](c.png) |

- ![in a list](d.png)

[shot]: <shots/e f.png> \"title\"
";

        assert_eq!(
            local_image_references(markdown),
            ["a.png", "dir/b.png", "shots/e f.png", "c.png", "d.png"]
        );
    }

    #[test]
    fn a_reference_appearing_more_than_once_is_listed_once() {
        let markdown = "![a](a.png) ![again](a.png) ![b](b.png) ![ref][r]\n\n[r]: a.png\n";

        assert_eq!(local_image_references(markdown), ["a.png", "b.png"]);
    }

    #[test]
    fn remote_references_with_any_scheme_are_not_local() {
        let markdown = "\
![web](https://example.com/a.png) ![plain](http://example.com/b.png)
![data](data:image/png;base64,AAAA) ![file](file:///tmp/c.png) ![other](x-custom+1.2:thing)
![protocol-relative](//example.com/g.png)
![local](d.png) ![absolute](/tmp/e.png) ![colon later](dir/f:g.png)
";

        assert_eq!(
            local_image_references(markdown),
            ["d.png", "/tmp/e.png", "dir/f:g.png"]
        );
    }

    #[test]
    fn a_query_or_fragment_stays_part_of_the_reference_as_written() {
        let markdown = "![a](a.png?raw=true) ![b](a.png#gh-dark-mode-only) ![c](a.png)\n";

        assert_eq!(
            local_image_references(markdown),
            ["a.png?raw=true", "a.png#gh-dark-mode-only", "a.png"]
        );
    }

    #[test]
    fn links_html_images_and_undefined_references_are_not_images() {
        let markdown =
            "[a link](a.png) <img src=\"b.png\"> ![undefined][nowhere] `![code](c.png)`\n";

        assert_eq!(local_image_references(markdown), Vec::<String>::new());
    }

    #[test]
    fn the_first_definition_of_a_label_wins() {
        let markdown = "![ref][Shot]\n\n[shot]: first.png\n[SHOT]: second.png\n";

        assert_eq!(local_image_references(markdown), ["first.png"]);
    }
}
