use gpui_kit::{Bounds, ListOffset, ListState, Pixels, px};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fit {
    Whole,
    Partly,
}

impl Fit {
    fn is_met(self, placed: Bounds<Pixels>, viewport: Bounds<Pixels>) -> bool {
        match self {
            Self::Whole => placed.top() >= viewport.top() && placed.bottom() <= viewport.bottom(),
            Self::Partly => placed.intersects(&viewport),
        }
    }
}

#[derive(Clone)]
pub(crate) struct BlockScroller(ListState);

impl BlockScroller {
    pub(crate) fn of(block_list: &ListState) -> Self {
        Self(block_list.clone())
    }

    pub(crate) fn scroll_block_to_top(&self, block: usize) {
        self.0.scroll_to(ListOffset {
            item_ix: block,
            offset_in_item: px(0.),
        });
    }

    pub(crate) fn bring_block_into_view(&self, block: usize, fit: Fit) {
        let viewport = self.0.viewport_bounds();
        let Some(placed) = self.0.bounds_for_item(block) else {
            self.scroll_block_to_top(block);
            return;
        };
        if fit.is_met(placed, viewport) {
            return;
        }
        if placed.top() < viewport.top() || placed.size.height > viewport.size.height {
            self.scroll_block_to_top(block);
        } else {
            self.0.scroll_to_reveal_item(block);
        }
    }
}
