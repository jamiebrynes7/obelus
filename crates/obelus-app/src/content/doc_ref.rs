use crate::content::doc_image::ImagesRef;
use crate::content::markdown::Block;
use crate::content::markdown_table::Cell;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CellAt {
    pub row: usize,
    pub position: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DocRef {
    pub block: usize,
    pub cell: Option<CellAt>,
}

impl DocRef {
    pub fn block(block: usize) -> Self {
        Self { block, cell: None }
    }

    pub fn cell(block: usize, row: usize, position: usize) -> Self {
        Self {
            block,
            cell: Some(CellAt { row, position }),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Referenced<'a> {
    Block(&'a Block),
    Cell(&'a Cell),
}

impl<'a> Referenced<'a> {
    pub fn rendered(self) -> &'a str {
        match self {
            Self::Block(block) => &block.rendered,
            Self::Cell(cell) => &cell.rendered,
        }
    }

    pub fn images(self) -> &'a ImagesRef {
        match self {
            Self::Block(block) => &block.images,
            Self::Cell(cell) => &cell.images,
        }
    }
}
