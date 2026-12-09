use gpui_kit::SharedString;

use crate::content::{BlockKind, DocImage, MarkdownDoc, SpotImages};
use crate::ui::annotation::{DocAnchor, DocSpot};

const HEADER_CELL_SEPARATOR: &str = " · ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Excerpt {
    Text(SharedString),
    Image(SharedString),
}

pub fn excerpt(
    anchor: &DocAnchor,
    doc: &MarkdownDoc,
    first_rendered_line: impl Fn(DocSpot) -> Option<String>,
) -> Excerpt {
    let spot = anchor.spot();
    let Some(block) = doc.blocks().get(spot.block) else {
        return Excerpt::Text("Block".into());
    };
    if let Some(region) = anchor.image_region() {
        let image = block
            .images
            .all()
            .iter()
            .find(|image| *image.name == *region.image);
        return Excerpt::Image(match image {
            Some(image) => image_name(image),
            None => region.image.clone().into(),
        });
    }
    if let Some(at) = spot.cell {
        let cell = block
            .table
            .as_ref()
            .and_then(|table| table.cell(at.row, at.position));
        if let Some(cell) = cell
            && let Some(image) = standalone_image(&cell.images)
        {
            return Excerpt::Image(image_name(image));
        }
        return text_or(first_rendered_line(spot), "Table cell");
    }
    if let Some(table) = &block.table {
        let header = table.rows.first().map(|cells| {
            (0..cells.len())
                .filter_map(|position| first_rendered_line(DocSpot::cell(spot.block, 0, position)))
                .collect::<Vec<_>>()
                .join(HEADER_CELL_SEPARATOR)
        });
        return text_or(header, kind_name(block.kind));
    }
    if let Some(image) = standalone_image(&block.images) {
        return Excerpt::Image(image_name(image));
    }
    text_or(first_rendered_line(spot), kind_name(block.kind))
}

fn standalone_image(images: &SpotImages) -> Option<&DocImage> {
    match images {
        SpotImages::Standalone(images) => images.first(),
        SpotImages::None | SpotImages::InText(_) => None,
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

    fn anchor(spot: DocSpot, doc: &MarkdownDoc) -> DocAnchor {
        DocAnchor::of(spot, doc, Path::new(FILE)).unwrap()
    }

    fn shown(texts: &[(DocSpot, &str)]) -> impl Fn(DocSpot) -> Option<String> {
        let texts: HashMap<DocSpot, String> = texts
            .iter()
            .map(|(spot, text)| (*spot, (*text).to_owned()))
            .collect();
        move |spot| {
            texts
                .get(&spot)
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
            excerpt(
                &anchor(DocSpot::block(0), &doc),
                &doc,
                shown(&[(DocSpot::block(0), "Decide them\nand then ship")]),
            ),
            text("Decide them")
        );
    }

    #[test]
    fn a_code_block_shows_its_first_non_blank_line() {
        let doc = MarkdownDoc::parse("```rust\n\nfn main() {}\n```\n");

        assert_eq!(
            excerpt(
                &anchor(DocSpot::block(0), &doc),
                &doc,
                shown(&[(DocSpot::block(0), "\n  \nfn main() {}\n")]),
            ),
            text("fn main() {}")
        );
    }

    #[test]
    fn a_cell_shows_its_text_and_a_whole_table_its_header_cells() {
        let doc = MarkdownDoc::parse("| Step | Owner |\n| ---- | ----- |\n| Cut  | Ada   |\n");
        let rendered = &[
            (DocSpot::cell(0, 0, 0), "Step"),
            (DocSpot::cell(0, 0, 1), "Owner"),
            (DocSpot::cell(0, 1, 1), "Ada"),
        ];

        assert_eq!(
            excerpt(&anchor(DocSpot::cell(0, 1, 1), &doc), &doc, shown(rendered)),
            text("Ada")
        );
        assert_eq!(
            excerpt(&anchor(DocSpot::block(0), &doc), &doc, shown(rendered)),
            text("Step · Owner")
        );
    }

    #[test]
    fn an_image_shows_its_alt_text_or_else_its_name() {
        let doc = MarkdownDoc::parse("![The queue](queue.png)\n\n![](bare.png)\n");

        assert_eq!(
            excerpt(&anchor(DocSpot::block(0), &doc), &doc, shown(&[])),
            Excerpt::Image("The queue".into())
        );
        assert_eq!(
            excerpt(&anchor(DocSpot::block(1), &doc), &doc, shown(&[])),
            Excerpt::Image("bare.png".into())
        );
    }

    #[test]
    fn a_cell_holding_only_an_image_shows_the_image() {
        let doc = MarkdownDoc::parse("| Shot |\n| ---- |\n| ![The queue](queue.png) |\n");

        assert_eq!(
            excerpt(&anchor(DocSpot::cell(0, 1, 0), &doc), &doc, shown(&[])),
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
            excerpt(&region, &doc, shown(&[])),
            Excerpt::Image("The queue".into())
        );
    }

    #[test]
    fn a_spot_with_no_rendered_text_shows_its_kind() {
        let doc = MarkdownDoc::parse("```\n```\n\n| A |\n| - |\n| b |\n");

        assert_eq!(
            excerpt(
                &anchor(DocSpot::block(0), &doc),
                &doc,
                shown(&[(DocSpot::block(0), "  \n")])
            ),
            text("Code block")
        );
        assert_eq!(
            excerpt(&anchor(DocSpot::block(1), &doc), &doc, shown(&[])),
            text("Table")
        );
        assert_eq!(
            excerpt(&anchor(DocSpot::cell(1, 1, 0), &doc), &doc, shown(&[])),
            text("Table cell")
        );
    }
}
