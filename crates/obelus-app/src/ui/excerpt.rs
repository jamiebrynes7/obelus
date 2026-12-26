use gpui_kit::SharedString;

use crate::content::{BlockKind, DocImage, DocRef, ImagesRef, MarkdownDoc, RowPlace};
use crate::ui::annotation::DocAnchor;

const HEADER_CELL_SEPARATOR: &str = " · ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Excerpt {
    Text(SharedString),
    Image(SharedString),
}

impl Excerpt {
    pub fn of(
        anchor: &DocAnchor,
        doc: &MarkdownDoc,
        first_rendered_line: impl Fn(DocRef) -> Option<String>,
    ) -> Self {
        let doc_ref = anchor.doc_ref();
        let Some(block) = doc.blocks().get(doc_ref.block) else {
            return Self::Text("Block".into());
        };
        if let Some(region) = anchor.image_region() {
            let image = block
                .images
                .all()
                .iter()
                .find(|image| *image.name == *region.image);
            return Self::Image(match image {
                Some(image) => image_name(image),
                None => region.image.clone().into(),
            });
        }
        if doc_ref.cell.is_some() {
            if let Some(image) = doc
                .resolve(doc_ref)
                .and_then(|referenced| standalone_image(referenced.images()))
            {
                return Self::Image(image_name(image));
            }
            return text_or(first_rendered_line(doc_ref), "Table cell");
        }
        if let Some(table) = &block.table {
            let header = table
                .rows
                .first()
                .filter(|_| table.row_place(0) == RowPlace::Header)
                .map(|cells| {
                    (0..cells.len())
                        .filter_map(|position| {
                            first_rendered_line(DocRef::cell(doc_ref.block, 0, position))
                        })
                        .collect::<Vec<_>>()
                        .join(HEADER_CELL_SEPARATOR)
                });
            return text_or(header, kind_name(block.kind));
        }
        if let Some(image) = standalone_image(&block.images) {
            return Self::Image(image_name(image));
        }
        text_or(first_rendered_line(doc_ref), kind_name(block.kind))
    }
}

fn standalone_image(images: &ImagesRef) -> Option<&DocImage> {
    match images {
        ImagesRef::Standalone(images) => images.first(),
        ImagesRef::None | ImagesRef::InText(_) => None,
    }
}

fn text_or(text: Option<String>, kind: &'static str) -> Excerpt {
    match text.filter(|text| !text.trim().is_empty()) {
        Some(text) => Excerpt::Text(text.into()),
        None => Excerpt::Text(kind.into()),
    }
}

pub fn first_non_blank_line(text: &str) -> Option<&str> {
    text.lines().map(str::trim).find(|line| !line.is_empty())
}

fn image_name(image: &DocImage) -> SharedString {
    if image.alt.trim().is_empty() {
        image.name.to_string().into()
    } else {
        image.alt.to_string().into()
    }
}

fn kind_name(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Heading { .. } => "Heading",
        BlockKind::Paragraph => "Paragraph",
        BlockKind::ListItem => "List item",
        BlockKind::Code => "Code block",
        BlockKind::Table => "Table",
        BlockKind::Quote => "Quote",
        BlockKind::Footnote => "Footnote",
        BlockKind::Rule => "Rule",
        BlockKind::FrontMatter => "Front matter",
        BlockKind::Other => "Block",
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::path::Path;

    use obelus_protocol::PixelRegion;

    use super::*;

    const FILE: &str = "/repos/alpha/doc.md";

    fn anchor(doc_ref: DocRef, doc: &MarkdownDoc) -> DocAnchor {
        DocAnchor::of(doc_ref, doc, Path::new(FILE)).unwrap()
    }

    fn shown(texts: &[(DocRef, &str)]) -> impl Fn(DocRef) -> Option<String> {
        let texts: HashMap<DocRef, String> = texts
            .iter()
            .map(|(doc_ref, text)| (*doc_ref, (*text).to_owned()))
            .collect();
        move |doc_ref| {
            texts
                .get(&doc_ref)
                .and_then(|text| first_non_blank_line(text))
                .map(str::to_owned)
        }
    }

    fn text(text: &str) -> Excerpt {
        Excerpt::Text(text.to_owned().into())
    }

    #[test]
    fn a_text_block_shows_the_first_line_of_what_is_rendered() {
        let doc = MarkdownDoc::parse("- Decide them\n  and then ship\n");

        assert_eq!(
            Excerpt::of(
                &anchor(DocRef::block(0), &doc),
                &doc,
                shown(&[(DocRef::block(0), "Decide them\nand then ship")]),
            ),
            text("Decide them")
        );
    }

    #[test]
    fn a_code_block_shows_its_first_non_blank_line() {
        let doc = MarkdownDoc::parse("```rust\n\nfn main() {}\n```\n");

        assert_eq!(
            Excerpt::of(
                &anchor(DocRef::block(0), &doc),
                &doc,
                shown(&[(DocRef::block(0), "\n  \nfn main() {}\n")]),
            ),
            text("fn main() {}")
        );
    }

    #[test]
    fn a_cell_shows_its_text_and_a_whole_table_its_header_cells() {
        let doc = MarkdownDoc::parse("| Step | Owner |\n| ---- | ----- |\n| Cut  | Ada   |\n");
        let rendered = &[
            (DocRef::cell(0, 0, 0), "Step"),
            (DocRef::cell(0, 0, 1), "Owner"),
            (DocRef::cell(0, 1, 1), "Ada"),
        ];

        assert_eq!(
            Excerpt::of(&anchor(DocRef::cell(0, 1, 1), &doc), &doc, shown(rendered)),
            text("Ada")
        );
        assert_eq!(
            Excerpt::of(&anchor(DocRef::block(0), &doc), &doc, shown(rendered)),
            text("Step · Owner")
        );
    }

    #[test]
    fn a_whole_front_matter_table_shows_its_kind_not_its_first_row() {
        let doc = MarkdownDoc::parse("---\nDate: 2026-12-18\n---\n");
        let rendered = &[
            (DocRef::cell(0, 0, 0), "Date"),
            (DocRef::cell(0, 0, 1), "2026-12-18"),
        ];

        assert_eq!(
            Excerpt::of(&anchor(DocRef::block(0), &doc), &doc, shown(rendered)),
            text("Front matter")
        );
    }

    #[test]
    fn an_image_shows_its_alt_text_or_else_its_name() {
        let doc = MarkdownDoc::parse("![The queue](queue.png)\n\n![](bare.png)\n");

        assert_eq!(
            Excerpt::of(&anchor(DocRef::block(0), &doc), &doc, shown(&[])),
            Excerpt::Image("The queue".into())
        );
        assert_eq!(
            Excerpt::of(&anchor(DocRef::block(1), &doc), &doc, shown(&[])),
            Excerpt::Image("bare.png".into())
        );
    }

    #[test]
    fn a_cell_holding_only_an_image_shows_the_image() {
        let doc = MarkdownDoc::parse("| Shot |\n| ---- |\n| ![The queue](queue.png) |\n");

        assert_eq!(
            Excerpt::of(&anchor(DocRef::cell(0, 1, 0), &doc), &doc, shown(&[])),
            Excerpt::Image("The queue".into())
        );
    }

    #[test]
    fn a_region_of_an_image_shows_the_image_it_is_on() {
        let doc = MarkdownDoc::parse("![The queue](queue.png)\n");
        let image = &doc.blocks()[0].images.all()[0];
        let region = DocAnchor::on_image_region(
            0,
            image,
            PixelRegion::try_from([1, 2, 3, 4]).unwrap(),
            &doc,
            Path::new(FILE),
        )
        .unwrap();

        assert_eq!(
            Excerpt::of(&region, &doc, shown(&[])),
            Excerpt::Image("The queue".into())
        );
    }

    #[test]
    fn a_ref_with_no_rendered_text_shows_its_kind() {
        let doc = MarkdownDoc::parse("```\n```\n\n| A |\n| - |\n| b |\n");

        assert_eq!(
            Excerpt::of(
                &anchor(DocRef::block(0), &doc),
                &doc,
                shown(&[(DocRef::block(0), "  \n")])
            ),
            text("Code block")
        );
        assert_eq!(
            Excerpt::of(&anchor(DocRef::block(1), &doc), &doc, shown(&[])),
            text("Table")
        );
        assert_eq!(
            Excerpt::of(&anchor(DocRef::cell(1, 1, 0), &doc), &doc, shown(&[])),
            text("Table cell")
        );
    }
}
