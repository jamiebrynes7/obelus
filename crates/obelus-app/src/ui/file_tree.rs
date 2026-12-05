use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::diff::DiffState;
use gpui_kit::component::input::Input;
use gpui_kit::component::list::ListItem;
use gpui_kit::component::resizable::{HandleEdge, resize_handle};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::tree::{TreeEntry, tree};
use gpui_kit::component::{ActiveTheme, Icon, Sizable};
use gpui_kit::{
    AnyElement, AnyView, App, Axis, ClickEvent, Context, DragMoveEvent, Empty, Entity, FontWeight,
    IntoElement, ParentElement, Pixels, Render, SharedString, Styled, TestSupportExt, Window, div,
    prelude::*, px,
};

use crate::ui::QueueWindow;
use crate::ui::diff::ReviewDiff;
use crate::ui::file_change::{FileChange, FileChanges};
use crate::ui::file_filter::FileFilterField;
use crate::ui::reviewed_files::ReviewedFiles;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FileTreeWidth(Pixels);

impl FileTreeWidth {
    pub const NARROWEST: Self = Self(px(160.));
    pub const WIDEST: Self = Self(px(480.));

    pub fn clamped(width: Pixels) -> Self {
        Self(width.clamp(Self::NARROWEST.0, Self::WIDEST.0))
    }

    pub fn pixels(self) -> Pixels {
        self.0
    }
}

impl Default for FileTreeWidth {
    fn default() -> Self {
        Self(px(240.))
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct FileTreeColumn {
    pub hidden: bool,
    pub width: FileTreeWidth,
}

#[derive(Clone)]
struct FileTreeEdgeDrag;

impl Render for FileTreeEdgeDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

const INDENT_PER_DEPTH: Pixels = px(8.);

pub fn file_tree(
    review: &ReviewDiff,
    reviewed_files: Option<&ReviewedFiles>,
    column: FileTreeColumn,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    if column.hidden {
        return hidden_file_tree(cx);
    }
    let theme = cx.theme();
    let diff = review.state().clone();
    let file_changes = review.file_changes().clone();
    let progress = reviewed_files.map(|reviewed| reviewed.progress_through(review.file_paths()));
    let reviewed_files = reviewed_files.cloned().map(Rc::new);
    div()
        .id("file-tree")
        .test_support()
        .relative()
        .w(column.width.pixels())
        .min_w(FileTreeWidth::NARROWEST.pixels())
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .border_r_1()
        .border_color(theme.border)
        .on_drag_move(
            cx.listener(|this, event: &DragMoveEvent<FileTreeEdgeDrag>, _, cx| {
                let width = event.event.position.x - event.bounds.left();
                this.resize_file_tree(FileTreeWidth::clamped(width), cx);
            }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .pl_3()
                .pr_1()
                .py_1()
                .border_b_1()
                .border_color(theme.border)
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap_2()
                        .min_w_0()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(div().font_weight(FontWeight::SEMIBOLD).child("Files"))
                        .children(progress.map(reviewed_progress)),
                )
                .child(file_tree_toggle(
                    "hide-file-tree",
                    IconName::ChevronsLeft,
                    "Hide files",
                    cx,
                )),
        )
        .children(review.file_filter().map(|field| file_filter(field, cx)))
        .child(div().flex_1().min_h_0().py_1().child(matching_files(
            review,
            diff,
            file_changes,
            reviewed_files,
            cx,
        )))
        .child(
            resize_handle("file-tree-edge", Axis::Horizontal)
                .inside(HandleEdge::Trailing)
                .on_drag(FileTreeEdgeDrag, |drag, _, _, cx| cx.new(|_| drag.clone())),
        )
        .into_any_element()
}

fn file_filter(field: &FileFilterField, cx: &Context<QueueWindow>) -> impl IntoElement {
    div()
        .id("file-filter")
        .test_support()
        .px_2()
        .py_1()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(
            Input::new(field.input())
                .small()
                .cleanable(true)
                .prefix(Icon::new(IconName::Search).xsmall())
                .aria_label("Filter files"),
        )
}

fn matching_files(
    review: &ReviewDiff,
    diff: Entity<DiffState>,
    file_changes: Rc<FileChanges>,
    reviewed_files: Option<Rc<ReviewedFiles>>,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let file_tree = review.file_tree();
    if file_tree.read(cx).entry(0).is_none() {
        return div()
            .id("no-matching-files")
            .test_support()
            .px_3()
            .py_1()
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .child("No files match")
            .into_any_element();
    }
    tree(file_tree, move |ix, entry, _, _, cx| {
        let reviewed = reviewed_files
            .as_ref()
            .is_some_and(|reviewed| reviewed.contains(&entry.item().id));
        file_tree_row(ix, entry, &diff, &file_changes, reviewed, cx)
    })
    .into_any_element()
}

fn hidden_file_tree(cx: &Context<QueueWindow>) -> AnyElement {
    div()
        .id("file-tree")
        .test_support()
        .h_full()
        .flex_shrink_0()
        .p_1()
        .border_r_1()
        .border_color(cx.theme().border)
        .child(file_tree_toggle(
            "show-file-tree",
            IconName::FolderTree,
            "Show files",
            cx,
        ))
        .into_any_element()
}

fn file_tree_toggle(
    id: &'static str,
    icon: IconName,
    action: &'static str,
    cx: &Context<QueueWindow>,
) -> Button {
    Button::new(id)
        .small()
        .ghost()
        .icon(Icon::new(icon))
        .tooltip(action)
        .accessibility_label(action)
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_file_tree(cx)))
}

fn file_tree_row(
    ix: usize,
    entry: &TreeEntry,
    diff: &Entity<DiffState>,
    file_changes: &Rc<FileChanges>,
    reviewed: bool,
    cx: &App,
) -> ListItem {
    let item = entry.item();
    let icon = match (entry.is_folder(), entry.is_expanded()) {
        (true, true) => IconName::FolderOpen,
        (true, false) => IconName::Folder,
        (false, _) => IconName::File,
    };
    let change = file_changes.get(&item.id).cloned();
    let (hovered_change, path) = (change.clone(), item.id.clone());
    let row = ListItem::new(ix)
        .pl(px(12.) + INDENT_PER_DEPTH * entry.depth() as f32)
        .pr_2()
        .py_0p5()
        .text_sm()
        .child(
            div()
                .id("file-tree-row-label")
                .tooltip(move |window, cx| {
                    let shown_path = match &hovered_change {
                        Some(change) => change.shown_path(&path),
                        None => path.clone(),
                    };
                    full_path_tooltip(shown_path, window, cx)
                })
                .flex()
                .items_center()
                .justify_between()
                .gap_1p5()
                .w_full()
                .min_w_0()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .min_w_0()
                        .child(Icon::new(icon).xsmall())
                        .child(div().truncate().child(item.label.clone())),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .flex_shrink_0()
                        .when(reviewed, |marks| marks.child(reviewed_mark(cx)))
                        .children(change.map(|change| file_change_mark(&change, cx))),
                ),
        );
    if entry.is_folder() {
        return row;
    }
    let (diff, path) = (diff.clone(), item.id.clone());
    row.on_click(move |_, _, cx| {
        diff.update(cx, |diff, cx| diff.scroll_to_file(&path, cx));
    })
}

fn reviewed_progress(progress: SharedString) -> impl IntoElement {
    div()
        .id("reviewed-progress")
        .test_support()
        .aria_label(progress.clone())
        .truncate()
        .child(progress)
}

fn reviewed_mark(cx: &App) -> AnyElement {
    div()
        .id("file-reviewed-mark")
        .test_support()
        .aria_label("Reviewed")
        .text_color(cx.theme().muted_foreground)
        .child(Icon::new(IconName::Check).xsmall())
        .into_any_element()
}

fn file_change_mark(change: &FileChange, cx: &App) -> AnyElement {
    let color = change.color(cx.theme());
    div()
        .id("file-change")
        .test_support()
        .aria_label(change.accessible_name())
        .flex_shrink_0()
        .size_2p5()
        .rounded_full()
        .border_1()
        .border_color(color)
        .bg(color.opacity(0.35))
        .into_any_element()
}

fn full_path_tooltip(full_path: SharedString, window: &mut Window, cx: &mut App) -> AnyView {
    Tooltip::element(move |_, _| {
        div()
            .id("file-tree-full-path")
            .test_support()
            .aria_label(full_path.clone())
            .child(full_path.clone())
    })
    .build(window, cx)
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    #[test]
    fn a_width_outside_the_bounds_is_clamped_to_the_nearest_bound() {
        assert_eq!(FileTreeWidth::clamped(px(300.)).pixels(), px(300.));
        assert_eq!(FileTreeWidth::clamped(px(40.)), FileTreeWidth::NARROWEST);
        assert_eq!(FileTreeWidth::clamped(px(900.)), FileTreeWidth::WIDEST);
    }
}
