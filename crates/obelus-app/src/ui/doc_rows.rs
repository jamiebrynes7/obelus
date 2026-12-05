use gpui_kit::{Bounds, IntoElement, ParentElement, Pixels, ScrollHandle, Window};

use crate::ui::comment_margin::redraw_next_frame;

#[derive(Clone)]
pub struct DocRows(ScrollHandle);

impl DocRows {
    pub fn leading_blocks_of(scroll: &ScrollHandle) -> Self {
        Self(scroll.clone())
    }

    pub fn block_bounds(&self, block: usize) -> Option<Bounds<Pixels>> {
        self.0.bounds_for_item(block)
    }

    pub fn scroll_block_to_top(&self, block: usize) {
        self.0.scroll_to_top_of_item(block);
    }

    pub fn bring_into_view(&self, shown: Bounds<Pixels>, window: &mut Window) {
        let viewport = self.0.bounds();
        if shown.top() >= viewport.top() && shown.bottom() <= viewport.bottom() {
            return;
        }
        let mut offset = self.0.offset();
        offset.y += viewport.center().y - shown.center().y;
        self.0.set_offset(offset);
        redraw_next_frame(window);
    }

    pub fn fill<Container: ParentElement>(
        container: Container,
        blocks: impl IntoIterator<Item = impl IntoElement>,
        after_blocks: impl IntoIterator<Item = impl IntoElement>,
    ) -> Container {
        container.children(blocks).children(after_blocks)
    }
}
