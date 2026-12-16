use std::collections::{BTreeMap, BTreeSet};

use gpui_kit::SharedString;
use gpui_kit::component::tree::TreeItem;

use crate::ui::file_change::FileChanges;
use crate::ui::reviewed_files::ReviewedFiles;

#[derive(Default)]
struct Folder<'a> {
    folders: BTreeMap<&'a str, Folder<'a>>,
    files: BTreeSet<(&'a str, &'a SharedString)>,
}

impl<'a> Folder<'a> {
    fn insert(&mut self, path: &'a SharedString) {
        let mut folder = self;
        let mut components = path_components(path).peekable();
        if components.peek().is_none() {
            folder.files.insert((path, path));
            return;
        }
        while let Some(component) = components.next() {
            if components.peek().is_none() {
                folder.files.insert((component, path));
            } else {
                folder = folder.folders.entry(component).or_default();
            }
        }
    }

    fn into_items(
        self,
        prefix: &str,
        changes: &FileChanges,
        reviewed: &ReviewedFiles,
        collapsed_folders: &BTreeSet<SharedString>,
    ) -> Vec<TreeItem> {
        let folders = self.folders.into_iter().map(|(name, folder)| {
            let id = format!("{prefix}{name}/");
            let children = folder.into_items(&id, changes, reviewed, collapsed_folders);
            let expanded = !collapsed_folders.contains(id.as_str());
            TreeItem::new(id, name.to_owned())
                .expanded(expanded)
                .children(children)
        });
        let files = self.files.into_iter().map(|(name, path)| {
            TreeItem::new(
                path.clone(),
                file_accessible_name(name, path, changes, reviewed),
            )
        });
        folders.chain(files).collect()
    }
}

fn path_components(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|component| !component.is_empty())
}

fn file_accessible_name(
    name: &str,
    path: &str,
    changes: &FileChanges,
    reviewed: &ReviewedFiles,
) -> String {
    let changed = match changes.get(path) {
        Some(change) => change.accessible_name_of(name),
        None => name.to_owned(),
    };
    if reviewed.contains(path) {
        format!("{changed}, reviewed")
    } else {
        changed
    }
}

pub fn files_in_tree_order<'a>(
    items: impl IntoIterator<Item = &'a TreeItem>,
) -> Vec<&'a SharedString> {
    let mut files = Vec::new();
    push_files_in_tree_order(items, &mut files);
    files
}

fn push_files_in_tree_order<'a>(
    items: impl IntoIterator<Item = &'a TreeItem>,
    files: &mut Vec<&'a SharedString>,
) {
    for item in items {
        if item.is_folder() {
            push_files_in_tree_order(&item.children, files);
        } else {
            files.push(&item.id);
        }
    }
}

pub fn item_name(id: &str) -> &str {
    path_components(id).last().unwrap_or(id)
}

pub fn file_tree_items<'a>(
    paths: impl IntoIterator<Item = &'a SharedString>,
    changes: &FileChanges,
    reviewed: &ReviewedFiles,
    collapsed_folders: &BTreeSet<SharedString>,
) -> Vec<TreeItem> {
    let mut root = Folder::default();
    for path in paths {
        root.insert(path);
    }
    root.into_items("", changes, reviewed, collapsed_folders)
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::diff::DiffFile;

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
        file_tree_items(
            &paths,
            &FileChanges::default(),
            &ReviewedFiles::default(),
            &BTreeSet::new(),
        )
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
    fn paths_that_differ_only_by_doubled_slashes_each_get_a_row_ordered_by_whole_path() {
        let items = tree_of(&["a/b.rs", "a//b.rs"]);

        assert_eq!(
            items.iter().map(shape).collect::<Vec<_>>(),
            [folder("a", vec![file("b.rs"), file("b.rs")])]
        );
        assert_eq!(files_in_tree_order(&items), ["a//b.rs", "a/b.rs"]);
    }

    #[test]
    fn a_path_repeated_in_the_patch_gets_one_row() {
        let items = tree_of(&["a/b.rs", "a/b.rs"]);

        assert_eq!(files_in_tree_order(&items), ["a/b.rs"]);
    }

    #[test]
    fn a_path_with_no_named_component_is_a_root_file_named_by_its_whole_path() {
        let items = tree_of(&["//", "", "a.rs"]);

        assert_eq!(
            items.iter().map(shape).collect::<Vec<_>>(),
            [file(""), file("//"), file("a.rs")]
        );
        assert_eq!(files_in_tree_order(&items), ["", "//", "a.rs"]);
    }

    #[test]
    fn every_distinct_path_is_listed_exactly_once() {
        let paths = [
            "", "/", "//", "a/", "a/b.rs", "a//b.rs", "a/b.rs", "/a/b.rs",
        ];

        let items = tree_of(&paths);

        let mut listed: Vec<&str> = files_in_tree_order(&items)
            .into_iter()
            .map(SharedString::as_ref)
            .collect();
        listed.sort_unstable();
        let mut distinct = paths.to_vec();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(listed, distinct);
    }

    #[test]
    fn folders_start_expanded() {
        let items = tree_of(&["src/app.rs"]);

        assert!(items[0].is_expanded());
    }

    #[test]
    fn a_folder_kept_collapsed_is_built_collapsed_and_its_children_keep_their_own_state() {
        let paths: Vec<SharedString> = vec!["src/ui/window.rs".into(), "docs/a.md".into()];
        let collapsed = BTreeSet::from([SharedString::from("src/")]);

        let items = file_tree_items(
            &paths,
            &FileChanges::default(),
            &ReviewedFiles::default(),
            &collapsed,
        );

        let [docs, src] = [&items[0], &items[1]];
        assert!(docs.is_expanded());
        assert!(!src.is_expanded());
        assert!(src.children[0].is_expanded());
    }

    #[test]
    fn a_changed_file_is_labelled_with_its_name_and_how_the_patch_changed_it() {
        let rename = "diff --git a/src/old.rs b/src/new.rs\nsimilarity index 100%\nrename from src/old.rs\nrename to src/new.rs\n";
        let files = DiffFile::parse(rename).unwrap();
        let paths: Vec<SharedString> = files.iter().map(DiffFile::path).cloned().collect();

        let items = file_tree_items(
            &paths,
            &FileChanges::of(&files),
            &ReviewedFiles::default(),
            &BTreeSet::new(),
        );

        assert_eq!(
            items.iter().map(shape).collect::<Vec<_>>(),
            [folder("src", vec![file("new.rs, renamed from src/old.rs")])]
        );
    }

    #[test]
    fn files_are_listed_in_tree_order_with_a_folder_before_a_root_file_that_sorts_before_it_byte_wise()
     {
        let items = tree_of(&["CLAUDE.md", "flake.nix", "nix/checks/deny-plannotator.nix"]);

        assert_eq!(
            files_in_tree_order(&items),
            ["nix/checks/deny-plannotator.nix", "CLAUDE.md", "flake.nix"]
        );
    }

    #[test]
    fn an_item_is_named_by_the_last_component_of_its_id() {
        assert_eq!(
            ["src/ui/window.rs", "src/ui/", "README.md"].map(item_name),
            ["window.rs", "ui", "README.md"]
        );
    }

    #[test]
    fn a_reviewed_file_is_labelled_reviewed_after_how_the_patch_changed_it() {
        let modified = "diff --git a/src/app.rs b/src/app.rs\n--- a/src/app.rs\n+++ b/src/app.rs\n@@ -1 +1 @@\n-a\n+b\n";
        let files = DiffFile::parse(modified).unwrap();
        let mut paths: Vec<SharedString> = files.iter().map(DiffFile::path).cloned().collect();
        paths.push("README.md".into());
        let mut reviewed = ReviewedFiles::default();
        reviewed.mark("src/app.rs".into(), true);
        reviewed.mark("README.md".into(), true);

        let items = file_tree_items(
            &paths,
            &FileChanges::of(&files),
            &reviewed,
            &BTreeSet::new(),
        );

        assert_eq!(
            items.iter().map(shape).collect::<Vec<_>>(),
            [
                folder("src", vec![file("app.rs, modified, reviewed")]),
                file("README.md, reviewed"),
            ]
        );
    }

    #[test]
    fn an_unreviewed_file_is_not_labelled_reviewed() {
        let paths: Vec<SharedString> = vec!["src/app.rs".into(), "README.md".into()];
        let mut reviewed = ReviewedFiles::default();
        reviewed.mark("README.md".into(), true);

        let items = file_tree_items(&paths, &FileChanges::default(), &reviewed, &BTreeSet::new());

        assert_eq!(
            items.iter().map(shape).collect::<Vec<_>>(),
            [
                folder("src", vec![file("app.rs")]),
                file("README.md, reviewed")
            ]
        );
    }

    fn every_item(items: &[TreeItem]) -> Vec<&TreeItem> {
        items
            .iter()
            .flat_map(|item| [item].into_iter().chain(every_item(&item.children)))
            .collect()
    }

    #[test]
    fn an_unchanged_item_is_named_by_its_id_as_it_is_labelled() {
        let items = tree_of(&[
            "src/ui/window.rs",
            "README.md",
            "/srv/app.rs",
            "src//lib.rs",
            "//",
            "",
        ]);

        for item in every_item(&items) {
            assert_eq!(item_name(&item.id), item.label.as_ref());
        }
    }
}
