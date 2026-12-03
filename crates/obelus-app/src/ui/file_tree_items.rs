use std::collections::BTreeMap;

use gpui_kit::SharedString;
use gpui_kit::component::tree::TreeItem;

#[derive(Default)]
struct Folder<'a> {
    folders: BTreeMap<&'a str, Folder<'a>>,
    files: BTreeMap<&'a str, &'a SharedString>,
}

impl<'a> Folder<'a> {
    fn insert(&mut self, path: &'a SharedString) {
        let mut folder = self;
        let mut components = path
            .split('/')
            .filter(|component| !component.is_empty())
            .peekable();
        while let Some(component) = components.next() {
            if components.peek().is_none() {
                folder.files.insert(component, path);
            } else {
                folder = folder.folders.entry(component).or_default();
            }
        }
    }

    fn into_items(self, prefix: &str) -> Vec<TreeItem> {
        let folders = self.folders.into_iter().map(|(name, folder)| {
            let id = format!("{prefix}{name}/");
            let children = folder.into_items(&id);
            TreeItem::new(id, name.to_owned())
                .expanded(true)
                .children(children)
        });
        let files = self
            .files
            .into_iter()
            .map(|(name, path)| TreeItem::new(path.clone(), name.to_owned()));
        folders.chain(files).collect()
    }
}

pub fn file_tree_items<'a>(paths: impl IntoIterator<Item = &'a SharedString>) -> Vec<TreeItem> {
    let mut root = Folder::default();
    for path in paths {
        root.insert(path);
    }
    root.into_items("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    enum Shape {
        Folder(String, Vec<Shape>),
        File(String),
    }

    fn folder(name: &str, children: Vec<Shape>) -> Shape {
        Shape::Folder(name.to_owned(), children)
    }

    fn file(name: &str) -> Shape {
        Shape::File(name.to_owned())
    }

    fn shape(item: &TreeItem) -> Shape {
        let label = item.label.to_string();
        if item.is_folder() {
            Shape::Folder(label, item.children.iter().map(shape).collect())
        } else {
            Shape::File(label)
        }
    }

    fn tree_of(paths: &[&str]) -> Vec<TreeItem> {
        let paths: Vec<SharedString> = paths.iter().map(|path| (*path).into()).collect();
        file_tree_items(&paths)
    }

    #[test]
    fn files_nest_under_their_folders_with_folders_before_files_and_each_by_name() {
        let items = tree_of(&["src/ui/window.rs", "README.md", "src/app.rs", "Cargo.toml"]);

        assert_eq!(
            items.iter().map(shape).collect::<Vec<_>>(),
            [
                folder(
                    "src",
                    vec![folder("ui", vec![file("window.rs")]), file("app.rs"),]
                ),
                file("Cargo.toml"),
                file("README.md"),
            ]
        );
    }

    #[test]
    fn a_file_is_identified_by_its_whole_path_and_a_folder_by_its_path_with_a_trailing_slash() {
        let items = tree_of(&["src/ui/window.rs"]);

        let src = &items[0];
        let ui = &src.children[0];
        assert_eq!(
            [&src.id, &ui.id, &ui.children[0].id].map(SharedString::as_ref),
            ["src/", "src/ui/", "src/ui/window.rs"]
        );
    }

    #[test]
    fn a_file_and_a_folder_sharing_a_name_stay_apart() {
        let items = tree_of(&["docs", "docs/guide.md"]);

        assert_eq!(
            items.iter().map(shape).collect::<Vec<_>>(),
            [folder("docs", vec![file("guide.md")]), file("docs"),]
        );
    }

    #[test]
    fn an_absolute_path_has_no_unnamed_folder() {
        let items = tree_of(&["/srv/app.rs", "src//lib.rs"]);

        assert_eq!(
            items.iter().map(shape).collect::<Vec<_>>(),
            [
                folder("src", vec![file("lib.rs")]),
                folder("srv", vec![file("app.rs")]),
            ]
        );
    }

    #[test]
    fn folders_start_expanded() {
        let items = tree_of(&["src/app.rs"]);

        assert!(items[0].is_expanded());
    }
}
