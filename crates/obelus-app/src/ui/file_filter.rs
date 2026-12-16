use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{App, AppContext, Entity, Subscription, Window};

use crate::ui::file_tree_source::FileTreeSource;

pub struct FileFilter {
    lowercase_text: String,
}

impl FileFilter {
    pub fn new(text: &str) -> Self {
        Self {
            lowercase_text: text.to_lowercase(),
        }
    }

    pub fn matches(&self, path: &str) -> bool {
        path.to_lowercase().contains(&self.lowercase_text)
    }
}

pub struct FileFilterField {
    input: Entity<InputState>,
    _narrows_the_tree: Subscription,
}

impl FileFilterField {
    pub fn new(source: FileTreeSource, window: &mut Window, cx: &mut App) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Filter files"));
        let narrows_the_tree = cx.subscribe(&input, move |input, event, cx| {
            if let InputEvent::Change = event {
                let filter = FileFilter::new(&input.read(cx).value());
                source.narrow_to(filter, cx);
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
