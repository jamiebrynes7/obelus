use std::sync::Arc;

use markdown::mdast::Node;
use markdown::{ParseOptions, to_mdast};
use obelus_protocol::{ImageDefinitions, is_remote_image_reference};

use crate::content::markdown::{escaped, position_of};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocImage {
    pub name: Arc<str>,
    pub alt: Arc<str>,
    pub source: Arc<str>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum SpotImages {
    #[default]
    None,
    Standalone(Vec<DocImage>),
    InText(Vec<DocImage>),
}

impl SpotImages {
    pub fn all(&self) -> &[DocImage] {
        match self {
            Self::None => &[],
            Self::Standalone(images) | Self::InText(images) => images,
        }
    }
}

pub(super) fn spot_images<'a>(
    container: &'a Node,
    source: &str,
    definitions: &ImageDefinitions<'a>,
    is_attached: &dyn Fn(&str) -> bool,
) -> SpotImages {
    let mut images = Vec::new();
    let mut only_images = true;
    for child in container.children().into_iter().flatten() {
        match child {
            Node::Text(text) if text.value.trim().is_empty() => {}
            Node::Break(_) => {}
            Node::Image(_) | Node::ImageReference(_) => match definitions.destination_of(child) {
                Some(name) if !is_remote_image_reference(name) && is_attached(name) => {
                    images.push(DocImage {
                        name: Arc::from(name),
                        alt: Arc::from(alt_of(child)),
                        source: Arc::from(written(child, source)),
                    })
                }
                _ => only_images = false,
            },
            _ => only_images = false,
        }
    }
    match (images.is_empty(), only_images) {
        (true, _) => SpotImages::None,
        (false, true) => SpotImages::Standalone(images),
        (false, false) => SpotImages::InText(images),
    }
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

const IN_TEXT_MARK: &str = "🖼\u{FE0F}";

pub(super) fn with_images_as_alt_text(rendered: &str, images: &SpotImages) -> String {
    let root = to_mdast(rendered, &ParseOptions::gfm())
        .expect("markdown parses without error unless MDX is enabled");
    let in_text: &[DocImage] = match images {
        SpotImages::InText(in_text) => in_text,
        SpotImages::None | SpotImages::Standalone(_) => &[],
    };
    let mut found = Vec::new();
    collect_images(&root, &mut found);
    let mut text = rendered.to_owned();
    for image in found.into_iter().rev() {
        let written = written(image, rendered);
        let alt = escaped(alt_of(image));
        let shown = if in_text.iter().any(|drawn| *drawn.source == *written) {
            marked_in_text(&alt)
        } else {
            alt
        };
        let position = position_of(image);
        text.replace_range(position.start.offset..position.end.offset, &shown);
    }
    text
}

fn marked_in_text(alt: &str) -> String {
    if alt.is_empty() {
        IN_TEXT_MARK.to_owned()
    } else {
        format!("{IN_TEXT_MARK} *{}*", alt.trim())
    }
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

    fn images_in(markdown: &str) -> SpotImages {
        let root = to_mdast(markdown, &ParseOptions::gfm()).unwrap();
        let definitions = ImageDefinitions::of(&root);
        let paragraph = &root.children().unwrap()[0];
        spot_images(paragraph, markdown, &definitions, &|_| true)
    }

    fn named(images: &SpotImages) -> Vec<(String, String, String)> {
        images
            .all()
            .iter()
            .map(|image| {
                (
                    image.name.to_string(),
                    image.alt.to_string(),
                    image.source.to_string(),
                )
            })
            .collect()
    }

    fn standalone_in(markdown: &str) -> Vec<(String, String, String)> {
        match images_in(markdown) {
            standalone @ SpotImages::Standalone(_) => named(&standalone),
            _ => Vec::new(),
        }
    }

    fn in_text(markdown: &str) -> Vec<String> {
        match images_in(markdown) {
            SpotImages::InText(images) => {
                images.iter().map(|image| image.name.to_string()).collect()
            }
            _ => Vec::new(),
        }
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
    fn a_local_image_beside_text_is_carried_in_the_text_and_a_remote_undefined_or_linked_one_is_not()
     {
        assert_eq!(
            in_text("See ![one](a.png) and ![two][b]\n\n[b]: b.png\n"),
            ["a.png", "b.png"]
        );
        assert_eq!(in_text("![one](a.png) ![nowhere][x]\n"), ["a.png"]);
        assert_eq!(
            in_text("![one](a.png) ![remote](https://x.test/b.png)\n"),
            ["a.png"]
        );
        assert_eq!(
            in_text("Badge: [![badge](a.png)](https://x.test)\n"),
            Vec::<String>::new()
        );
        assert_eq!(images_in("Plain text\n"), SpotImages::None);
    }

    #[test]
    fn every_image_is_shown_as_its_escaped_alt_text() {
        assert_eq!(
            with_images_as_alt_text(
                "See ![a *bold* alt](a.png) and ![ref][r]\n\n[r]: b.png",
                &SpotImages::None
            ),
            "See a bold alt and ref\n\n[r]: b.png"
        );
        assert_eq!(
            with_images_as_alt_text("[![badge](a.png)](https://x.test)", &SpotImages::None),
            "[badge](https://x.test)"
        );
        assert_eq!(
            with_images_as_alt_text("No images", &SpotImages::None),
            "No images"
        );
    }

    fn shown(markdown: &str) -> String {
        with_images_as_alt_text(markdown, &images_in(markdown))
    }

    #[test]
    fn an_image_in_the_text_is_marked_where_it_is_written_and_any_other_is_its_alt() {
        assert_eq!(
            shown(
                "See ![the queue](a.png), ![ref][r], ![](c.png) and ![logo](https://x.test/l.png)\n\n[r]: b.png"
            ),
            "See 🖼\u{FE0F} *the queue*, 🖼\u{FE0F} *ref*, 🖼\u{FE0F} and logo\n\n[r]: b.png"
        );
        assert_eq!(
            shown("Badge: [![badge](a.png)](https://x.test)"),
            "Badge: [badge](https://x.test)"
        );
        assert_eq!(shown("![alone](a.png)"), "alone");
    }
}
