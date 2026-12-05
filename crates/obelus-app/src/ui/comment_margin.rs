use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use gpui_kit::{Bounds, Pixels, Window, px};

use crate::ui::doc_rows::DocRows;

const GAP_BETWEEN_GROUPS: Pixels = px(16.);

#[derive(Clone, Default)]
pub struct CommentMargin(Rc<RefCell<MarginState>>);

#[derive(Default)]
struct MarginState {
    group_heights: BTreeMap<usize, Pixels>,
    placed_against: PlacedAgainst,
    revealing: Option<usize>,
    located: Option<usize>,
}

#[derive(Default, PartialEq)]
struct PlacedAgainst {
    block_tops: BTreeMap<usize, Pixels>,
    doc_bottom: Option<Pixels>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Placements {
    pub nudges: BTreeMap<usize, Pixels>,
    pub overhang: Pixels,
}

impl CommentMargin {
    pub fn reveal(&self, block: usize) {
        self.0.borrow_mut().revealing = Some(block);
    }

    pub fn toggle_located(&self, block: usize) {
        let mut state = self.0.borrow_mut();
        if state.located == Some(block) {
            state.located = None;
            return;
        }
        state.located = Some(block);
        state.revealing = Some(block);
    }

    pub fn is_located(&self, block: usize) -> bool {
        self.0.borrow().located == Some(block)
    }

    pub fn forget_all_but(&self, commented: &[usize]) {
        let mut state = self.0.borrow_mut();
        state
            .group_heights
            .retain(|block, _| commented.contains(block));
        let is_stale =
            |block: &Option<usize>| block.is_some_and(|block| !commented.contains(&block));
        if is_stale(&state.located) {
            state.located = None;
        }
        if is_stale(&state.revealing) {
            state.revealing = None;
        }
    }

    pub fn placements(
        &self,
        rows: &DocRows,
        block_count: usize,
        commented: &[usize],
    ) -> Placements {
        let mut state = self.0.borrow_mut();
        state.placed_against = placed_against(rows, block_count, commented);
        let Some(doc_bottom) = state.placed_against.doc_bottom else {
            return Placements::default();
        };
        let groups: Vec<MarginGroup> = state
            .placed_against
            .block_tops
            .iter()
            .filter_map(|(&block, &top)| {
                Some(MarginGroup {
                    block,
                    top,
                    height: state.group_heights.get(&block).copied()?,
                })
            })
            .collect();
        stacked(&groups, doc_bottom)
    }

    pub fn measured(
        &self,
        block: usize,
        group: Bounds<Pixels>,
        rows: &DocRows,
        block_count: usize,
        window: &mut Window,
    ) {
        let mut state = self.0.borrow_mut();
        let height = group.size.height;
        let resized = state.group_heights.insert(block, height) != Some(height);
        let commented: Vec<usize> = state.placed_against.block_tops.keys().copied().collect();
        let moved = state.placed_against != placed_against(rows, block_count, &commented);
        if resized || moved {
            redraw_next_frame(window);
            return;
        }
        if state.revealing == Some(block) {
            state.revealing = None;
            rows.bring_into_view(group, window);
        }
    }
}

fn placed_against(rows: &DocRows, block_count: usize, commented: &[usize]) -> PlacedAgainst {
    let first = rows.block_bounds(0);
    let last = block_count
        .checked_sub(1)
        .and_then(|last| rows.block_bounds(last));
    let (Some(first), Some(last)) = (first, last) else {
        return PlacedAgainst::default();
    };
    PlacedAgainst {
        block_tops: commented
            .iter()
            .filter_map(|&block| Some((block, rows.block_bounds(block)?.top() - first.top())))
            .collect(),
        doc_bottom: Some(last.bottom() - first.top()),
    }
}

pub fn redraw_next_frame(window: &Window) {
    window.on_next_frame(|window, _| window.refresh());
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct MarginGroup {
    block: usize,
    top: Pixels,
    height: Pixels,
}

fn stacked(groups: &[MarginGroup], doc_bottom: Pixels) -> Placements {
    let mut nudges = BTreeMap::new();
    let mut free_from = Pixels::MIN;
    let mut margin_bottom = doc_bottom;
    for group in groups {
        let placed_at = group.top.max(free_from);
        nudges.insert(group.block, placed_at - group.top);
        free_from = placed_at + group.height + GAP_BETWEEN_GROUPS;
        margin_bottom = margin_bottom.max(placed_at + group.height);
    }
    Placements {
        nudges,
        overhang: margin_bottom - doc_bottom,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(block: usize, top: f32, height: f32) -> MarginGroup {
        MarginGroup {
            block,
            top: px(top),
            height: px(height),
        }
    }

    #[test]
    fn located_comments_are_forgotten_once_their_block_has_none() {
        let margin = CommentMargin::default();
        margin.toggle_located(3);

        margin.forget_all_but(&[1]);

        assert!(!margin.is_located(3));
    }

    #[test]
    fn a_group_with_room_sits_level_with_its_block() {
        let placements = stacked(&[group(0, 0., 40.), group(3, 100., 40.)], px(300.));

        assert_eq!(placements.overhang, px(0.));
        assert_eq!(
            placements.nudges.into_iter().collect::<Vec<_>>(),
            [(0, px(0.)), (3, px(0.))]
        );
    }

    #[test]
    fn a_group_that_would_overlap_the_one_above_is_nudged_below_it() {
        let placements = stacked(
            &[group(0, 0., 120.), group(1, 30., 40.), group(2, 60., 40.)],
            px(300.),
        );

        assert_eq!(
            placements.nudges.into_iter().collect::<Vec<_>>(),
            [(0, px(0.)), (1, px(106.)), (2, px(132.))]
        );
    }

    #[test]
    fn groups_running_past_the_last_block_overhang_it_by_the_difference() {
        let placements = stacked(&[group(0, 0., 50.), group(1, 20., 50.)], px(60.));

        assert_eq!(placements.overhang, px(56.));
    }
}
