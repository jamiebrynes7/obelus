use std::sync::Arc;

use markdown::mdast::Node;
use markdown::{ParseOptions, to_mdast};
use obelus_protocol::ImageDefinitions;

use crate::content::markdown::{escaped, position_of};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocImage {
    pub name: Arc<str>,
    pub alt: Arc<str>,
    pub source: Arc<str>,
}

pub(super) fn standalone_images<'a>(
    container: &'a Node,
    source: &str,
    definitions: &ImageDefinitions<'a>,
) -> Vec<DocImage> {
    let mut images = Vec::new();
    for child in container.children().into_iter().flatten() {
        match child {
            Node::Text(text) if text.value.trim().is_empty() => {}
            Node::Break(_) => {}
            Node::Image(_) | Node::ImageReference(_) => {
                let Some(name) = definitions.destination_of(child) else {
                    return Vec::new();
                };
                images.push(DocImage {
                    name: Arc::from(name),
                    alt: Arc::from(alt_of(child)),
                    source: Arc::from(written(child, source)),
                });
            }
            _ => return Vec::new(),
        }
    }
    images
}

fn written<'s>(image: &Node, source: &'s str) -> &'s str {
    let position = position_of(image);
    &source[position.start.offset..position.end.offset]
}

fn alt_of(image: &Node) -> &str {
    match image {
        Node::Image(image) => &image.alt,
        Node::ImageReference(reference) => &reference.alt,
        _ => "",
    }
}

pub(super) fn with_images_as_alt_text(rendered: &str) -> String {
    let root = to_mdast(rendered, &ParseOptions::gfm())
        .expect("markdown parses without error unless MDX is enabled");
    let mut images = Vec::new();
    collect_images(&root, &mut images);
    let mut text = rendered.to_owned();
    for image in images.into_iter().rev() {
        let position = position_of(image);
        text.replace_range(
            position.start.offset..position.end.offset,
            &escaped(alt_of(image)),
        );
    }
    text
}

fn collect_images<'a>(node: &'a Node, into: &mut Vec<&'a Node>) {
    if matches!(node, Node::Image(_) | Node::ImageReference(_)) {
        into.push(node);
        return;
    }
    for child in node.children().into_iter().flatten() {
        collect_images(child, into);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standalone_in(markdown: &str) -> Vec<(String, String, String)> {
        let root = to_mdast(markdown, &ParseOptions::gfm()).unwrap();
        let definitions = ImageDefinitions::of(&root);
        let paragraph = &root.children().unwrap()[0];
        standalone_images(paragraph, markdown, &definitions)
            .into_iter()
            .map(|image| {
                (
                    image.name.to_string(),
                    image.alt.to_string(),
                    image.source.to_string(),
                )
            })
            .collect()
    }

    #[test]
    fn a_paragraph_of_only_local_images_is_standalone_each_written_as_in_the_doc() {
        let owned = |name: &str, alt: &str, written: &str| {
            (name.to_owned(), alt.to_owned(), written.to_owned())
        };
        assert_eq!(
            standalone_in("![one](a.png) ![two][b]\n![three](c%20d.png)\n\n[b]: shots/b.png\n"),
            [
                owned("a.png", "one", "![one](a.png)"),
                owned("shots/b.png", "two", "![two][b]"),
                owned("c%20d.png", "three", "![three](c%20d.png)"),
            ]
        );
    }

    #[test]
    fn an_image_beside_text_or_an_undefined_reference_is_not_standalone() {
        assert_eq!(standalone_in("See ![one](a.png)\n"), []);
        assert_eq!(standalone_in("![one](a.png) ![nowhere][x]\n"), []);
        assert_eq!(standalone_in("[![badge](a.png)](https://x.test)\n"), []);
        assert_eq!(standalone_in("Plain text\n"), []);
    }

    #[test]
    fn every_image_is_shown_as_its_escaped_alt_text() {
        assert_eq!(
            with_images_as_alt_text("See ![a *bold* alt](a.png) and ![ref][r]\n\n[r]: b.png"),
            "See a bold alt and ref\n\n[r]: b.png"
        );
        assert_eq!(
            with_images_as_alt_text("[![badge](a.png)](https://x.test)"),
            "[badge](https://x.test)"
        );
        assert_eq!(with_images_as_alt_text("No images"), "No images");
    }
}
