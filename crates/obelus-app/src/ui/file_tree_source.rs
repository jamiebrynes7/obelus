use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use gpui_kit::component::tree::{TreeItem, TreeState};
use gpui_kit::{App, AppContext, Entity, SharedString};

use crate::ui::file_change::FileChanges;
use crate::ui::file_filter::FileFilter;
use crate::ui::file_tree_items::file_tree_items;
use crate::ui::reviewed_files::ReviewedFiles;

struct TreeInputs {
    paths: Rc<[SharedString]>,
    changes: Rc<FileChanges>,
    filter: FileFilter,
    reviewed: ReviewedFiles,
}

impl TreeInputs {
    fn tree_items(&self, collapsed_folders: &BTreeSet<SharedString>) -> Vec<TreeItem> {
        file_tree_items(
            self.paths.iter().filter(|path| self.filter.matches(path)),
            &self.changes,
            &self.reviewed,
            collapsed_folders,
        )
    }
}

enum FolderExpansion {
    OpenEvery,
    KeepCollapsed,
}

#[derive(Clone)]
pub struct FileTreeSource {
    tree: Entity<TreeState>,
    inputs: Rc<RefCell<TreeInputs>>,
}

impl FileTreeSource {
    pub fn new(paths: Rc<[SharedString]>, changes: Rc<FileChanges>, cx: &mut App) -> Self {
        let inputs = TreeInputs {
            paths,
            changes,
            filter: FileFilter::new(""),
            reviewed: ReviewedFiles::default(),
        };
        let items = inputs.tree_items(&BTreeSet::new());
        Self {
            tree: cx.new(|cx| TreeState::new(cx).items(items)),
            inputs: Rc::new(RefCell::new(inputs)),
        }
    }

    pub fn tree(&self) -> &Entity<TreeState> {
        &self.tree
    }

    pub fn narrow_to(&self, filter: FileFilter, cx: &mut App) {
        self.inputs.borrow_mut().filter = filter;
        self.rebuild(FolderExpansion::OpenEvery, cx);
    }

    pub fn labels_reviewed(&self, reviewed: &ReviewedFiles) -> bool {
        self.inputs.borrow().reviewed == *reviewed
    }

    pub fn label_reviewed(&self, reviewed: ReviewedFiles, cx: &mut App) {
        self.inputs.borrow_mut().reviewed = reviewed;
        self.rebuild(FolderExpansion::KeepCollapsed, cx);
    }

    fn rebuild(&self, expansion: FolderExpansion, cx: &mut App) {
        let inputs = self.inputs.clone();
        self.tree.update(cx, |tree, cx| {
            let collapsed_folders = match expansion {
                FolderExpansion::OpenEvery => BTreeSet::new(),
                FolderExpansion::KeepCollapsed => collapsed_folders_of(tree),
            };
            let items = inputs.borrow().tree_items(&collapsed_folders);
            let selected = tree.selected_item().map(|item| item.id.clone());
            tree.set_items(items, cx);
            let still_shown = selected.and_then(|id| tree.index_of(&id));
            if still_shown.is_some() {
                tree.set_selected_index(still_shown, cx);
            }
        });
    }
}

pub fn root_items(tree: &TreeState) -> impl Iterator<Item = &TreeItem> {
    (0..)
        .map_while(|ix| tree.entry(ix))
        .filter(|entry| entry.depth() == 0)
        .map(|entry| entry.item())
}

fn collapsed_folders_of(tree: &TreeState) -> BTreeSet<SharedString> {
    let mut collapsed = BTreeSet::new();
    for root in root_items(tree) {
        push_collapsed_folders(root, &mut collapsed);
    }
    collapsed
}

fn push_collapsed_folders(item: &TreeItem, collapsed: &mut BTreeSet<SharedString>) {
    if !item.is_folder() {
        return;
    }
    if !item.is_expanded() {
        collapsed.insert(item.id.clone());
    }
    for child in &item.children {
        push_collapsed_folders(child, collapsed);
    }
}
