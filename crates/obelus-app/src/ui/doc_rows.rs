use gpui_kit::{Bounds, Pixels, ScrollHandle, Window};

#[derive(Clone)]
pub struct DocRows(ScrollHandle);

impl DocRows {
    pub fn leading_blocks_of(scroll: &ScrollHandle) -> Self {
        Self(scroll.clone())
    }

    pub fn scroll_block_to_top(&self, block: usize) {
        self.0.scroll_to_top_of_item(block);
    }

    pub fn bring_block_into_view(&self, block: usize) {
        self.0.scroll_to_item(block);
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
}

fn redraw_next_frame(window: &Window) {
    window.on_next_frame(|window, _| window.refresh());
}
