use std::sync::Arc;

use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::list::ListItem;
use gpui_kit::{
    AnyElement, App, Context, IntoElement, ParentElement, Pixels, Role, SharedString, Styled,
    TestSupportExt, div, prelude::*, px,
};

use crate::content::{BlockKind, MarkdownDoc};
use crate::ui::QueueWindow;
use crate::ui::block_scroller::BlockScroller;
use crate::ui::navigator::{Navigator, NavigatorColumn, NavigatorToggle};
use crate::ui::shown_doc::ShownDoc;

const CONTENTS_NAVIGATOR: Navigator = Navigator {
    id: "table-of-contents",
    title: "Contents",
    icon: IconName::TableOfContents,
    hide: NavigatorToggle {
        id: "hide-table-of-contents",
        action: "Hide contents",
    },
    show: NavigatorToggle {
        id: "show-table-of-contents",
        action: "Show contents",
    },
};

const INDENT_PER_LEVEL: Pixels = px(12.);

#[derive(Debug, Clone, PartialEq, Eq)]
struct ContentsEntry {
    block: usize,
    level: u8,
    title: Arc<str>,
    commented: bool,
}

impl ContentsEntry {
    fn all_in(doc: &MarkdownDoc, is_commented: impl Fn(usize) -> bool) -> Vec<Self> {
        let blocks = doc.blocks();
        let headings: Vec<(usize, u8)> = blocks
            .iter()
            .enumerate()
            .filter_map(|(index, block)| match block.kind {
                BlockKind::Heading { depth } => Some((index, depth)),
                _ => None,
            })
            .collect();
        let shallowest = headings.iter().map(|&(_, depth)| depth).min().unwrap_or(1);
        let section_ends = headings
            .iter()
            .skip(1)
            .map(|&(index, _)| index)
            .chain([blocks.len()]);
        headings
            .iter()
            .zip(section_ends)
            .map(|(&(block, depth), end)| Self {
                block,
                level: depth - shallowest,
                title: blocks[block].accessible_name.clone(),
                commented: (block..end).any(&is_commented),
            })
            .collect()
    }

    fn accessible_name(&self) -> SharedString {
        if self.commented {
            format!("{}, commented", self.title).into()
        } else {
            self.title.clone().into()
        }
    }
}

pub struct TableOfContents {
    entries: Vec<ContentsEntry>,
    scroller: BlockScroller,
}

impl TableOfContents {
    pub fn of(shown: &ShownDoc, is_commented: impl Fn(usize) -> bool) -> Self {
        Self {
            entries: ContentsEntry::all_in(&shown.annotated().doc, is_commented),
            scroller: BlockScroller::of(shown.block_list()),
        }
    }

    pub fn render(self, column: NavigatorColumn, cx: &Context<QueueWindow>) -> AnyElement {
        let Self { entries, scroller } = self;
        let listed = if entries.is_empty() {
            no_headings(cx)
        } else {
            div()
                .id("contents-entries")
                .role(Role::List)
                .test_support()
                .aria_label(CONTENTS_NAVIGATOR.title)
                .flex_1()
                .min_h_0()
                .py_1()
                .overflow_y_scroll()
                .children(
                    entries
                        .into_iter()
                        .map(|entry| contents_entry(entry, scroller.clone(), cx)),
                )
                .into_any_element()
        };
        CONTENTS_NAVIGATOR.render(column, None, [listed], cx)
    }
}

fn no_headings(cx: &App) -> AnyElement {
    div()
        .id("no-headings")
        .test_support()
        .px_3()
        .py_1()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child("No headings")
        .into_any_element()
}

fn contents_entry(entry: ContentsEntry, scroller: BlockScroller, cx: &App) -> AnyElement {
    let block = entry.block;
    let title = SharedString::from(entry.title.clone());
    ListItem::new(("contents-entry", block))
        .role(Role::ListItem)
        .accessibility_label(entry.accessible_name())
        .pl(px(12.) + INDENT_PER_LEVEL * f32::from(entry.level))
        .pr_2()
        .py_0p5()
        .text_sm()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_1p5()
                .w_full()
                .min_w_0()
                .child(div().truncate().child(title))
                .when(entry.commented, |row| row.child(commented_section_mark(cx))),
        )
        .on_click(move |_, window, _| {
            scroller.scroll_block_to_top(block);
            window.refresh();
        })
        .into_any_element()
}

fn commented_section_mark(cx: &App) -> AnyElement {
    div()
        .id("commented-section")
        .test_support()
        .flex_shrink_0()
        .size_2()
        .rounded_full()
        .bg(cx.theme().info)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outline(entries: &[ContentsEntry]) -> Vec<(usize, u8, &str, bool)> {
        entries
            .iter()
            .map(|entry| (entry.block, entry.level, &*entry.title, entry.commented))
            .collect()
    }

    #[test]
    fn each_heading_is_an_entry_levelled_from_the_shallowest_heading() {
        let doc = MarkdownDoc::parse("## Plan\n\nIntro.\n\n### Steps\n\n- one\n\n## Risks\n");

        assert_eq!(
            outline(&ContentsEntry::all_in(&doc, |_| false)),
            [
                (0, 0, "Plan", false),
                (2, 1, "Steps", false),
                (4, 0, "Risks", false),
            ]
        );
    }

    #[test]
    fn a_section_is_commented_when_its_heading_or_a_block_before_the_next_heading_is() {
        let doc =
            MarkdownDoc::parse("# Plan\n\nIntro.\n\n## Steps\n\n- one\n\n## Risks\n\nNone.\n");

        let commented = [1, 5];

        assert_eq!(
            outline(&ContentsEntry::all_in(&doc, |block| commented.contains(&block))),
            [
                (0, 0, "Plan", true),
                (2, 1, "Steps", false),
                (4, 1, "Risks", true),
            ]
        );
    }

    #[test]
    fn an_entry_is_named_by_its_title_and_says_when_its_section_is_commented() {
        let entry = |commented| ContentsEntry {
            block: 0,
            level: 0,
            title: "Plan".into(),
            commented,
        };

        assert_eq!(entry(false).accessible_name().as_ref(), "Plan");
        assert_eq!(entry(true).accessible_name().as_ref(), "Plan, commented");
    }

    #[test]
    fn a_doc_without_headings_has_no_contents() {
        let doc = MarkdownDoc::parse("Just a paragraph.\n");

        assert!(ContentsEntry::all_in(&doc, |_| true).is_empty());
    }
}
