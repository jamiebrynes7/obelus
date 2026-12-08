use std::rc::Rc;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::tree::{TreeItem, TreeState};
use gpui_kit::{App, AppContext, Entity, SharedString, Subscription, Window};

use crate::ui::file_change::FileChanges;
use crate::ui::file_tree_items::file_tree_items;

struct FileFilter {
    lowercase_text: String,
}

impl FileFilter {
    fn new(text: &str) -> Self {
        Self {
            lowercase_text: text.to_lowercase(),
        }
    }

    fn matches(&self, path: &str) -> bool {
        path.to_lowercase().contains(&self.lowercase_text)
    }
}

pub fn every_file_tree_item(paths: &[SharedString], changes: &FileChanges) -> Vec<TreeItem> {
    file_tree_items_matching(paths, changes, &FileFilter::new(""))
}

fn file_tree_items_matching(
    paths: &[SharedString],
    changes: &FileChanges,
    filter: &FileFilter,
) -> Vec<TreeItem> {
    file_tree_items(paths.iter().filter(|path| filter.matches(path)), changes)
}

pub struct FileFilterField {
    input: Entity<InputState>,
    _narrows_the_tree: Subscription,
}

impl FileFilterField {
    pub fn new(
        file_tree: &Entity<TreeState>,
        paths: Rc<[SharedString]>,
        changes: Rc<FileChanges>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Filter files"));
        let file_tree = file_tree.clone();
        let narrows_the_tree = cx.subscribe(&input, move |input, event, cx| {
            if let InputEvent::Change = event {
                let filter = FileFilter::new(&input.read(cx).value());
                show_files_matching(&file_tree, &paths, &changes, &filter, cx);
            }
        });
        Self {
            input,
            _narrows_the_tree: narrows_the_tree,
        }
    }

    pub fn input(&self) -> &Entity<InputState> {
        &self.input
    }
}

fn show_files_matching(
    file_tree: &Entity<TreeState>,
    paths: &[SharedString],
    changes: &FileChanges,
    filter: &FileFilter,
    cx: &mut App,
) {
    let items = file_tree_items_matching(paths, changes, filter);
    file_tree.update(cx, |tree, cx| {
        let selected = tree.selected_item().map(|item| item.id.clone());
        tree.set_items(items, cx);
        let still_shown = selected.and_then(|id| tree.index_of(&id));
        if still_shown.is_some() {
            tree.set_selected_index(still_shown, cx);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_text_matches_every_path() {
        assert!(FileFilter::new("").matches("src/ui/window.rs"));
    }

    #[test]
    fn a_path_matches_when_it_contains_the_text_ignoring_case() {
        let filter = FileFilter::new("WIN");

        assert!(filter.matches("src/ui/Window.rs"));
        assert!(!filter.matches("src/ui/sidebar.rs"));
    }

    #[test]
    fn the_text_matches_folders_and_names_of_the_whole_path() {
        assert!(FileFilter::new("ui/win").matches("src/ui/window.rs"));
        assert!(FileFilter::new("src").matches("src/ui/window.rs"));
    }
}
