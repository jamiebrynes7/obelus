use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::list::ListItem;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::tree::{TreeEntry, tree};
use gpui_kit::component::{ActiveTheme, Icon, Sizable};
use gpui_kit::{
    AnyElement, AnyView, App, Context, IntoElement, ParentElement, Pixels, SharedString, Styled,
    TestSupportExt, WeakEntity, Window, div, prelude::*, px,
};
use obelus_diff::DiffState;

use crate::ui::QueueWindow;
use crate::ui::diff::ReviewDiff;
use crate::ui::file_change::{FileChange, FileChanges};
use crate::ui::file_filter::FileFilterField;
use crate::ui::file_tree_items::item_name;
use crate::ui::navigator::{Navigator, NavigatorColumn, NavigatorToggle};
use crate::ui::reviewed_files::ReviewedFiles;

const INDENT_PER_DEPTH: Pixels = px(8.);

const FILE_TREE: Navigator = Navigator {
    id: "file-tree",
    title: "Files",
    icon: IconName::FolderTree,
    hide: NavigatorToggle {
        id: "hide-file-tree",
        action: "Hide files",
    },
    show: NavigatorToggle {
        id: "show-file-tree",
        action: "Show files",
    },
};

pub fn file_tree(
    review: &ReviewDiff,
    reviewed_files: Option<&ReviewedFiles>,
    column: NavigatorColumn,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let diff = review.state().downgrade();
    let file_changes = review.file_changes().clone();
    let progress = reviewed_files
        .map(|reviewed| reviewed_progress(reviewed.progress_through(review.file_paths())));
    let reviewed_files = reviewed_files.cloned().map(Rc::new);
    let filter = review.file_filter().map(|field| file_filter(field, cx));
    let files = div()
        .flex_1()
        .min_h_0()
        .py_1()
        .child(matching_files(
            review,
            diff,
            file_changes,
            reviewed_files,
            cx,
        ))
        .into_any_element();
    FILE_TREE.render(column, progress, filter.into_iter().chain([files]), cx)
}

fn file_filter(field: &FileFilterField, cx: &Context<QueueWindow>) -> AnyElement {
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
        .into_any_element()
}

fn matching_files(
    review: &ReviewDiff,
    diff: WeakEntity<DiffState>,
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

fn file_tree_row(
    ix: usize,
    entry: &TreeEntry,
    diff: &WeakEntity<DiffState>,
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
                        .child(
                            div()
                                .truncate()
                                .child(SharedString::from(item_name(&item.id))),
                        ),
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
        diff.update(cx, |diff, cx| diff.scroll_to_file(&path, cx))
            .ok();
    })
}

fn reviewed_progress(progress: SharedString) -> AnyElement {
    div()
        .id("reviewed-progress")
        .test_support()
        .aria_label(progress.clone())
        .truncate()
        .child(progress)
        .into_any_element()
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
