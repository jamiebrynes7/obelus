use std::collections::HashMap;

use gpui_kit::component::ThemeColor;
use gpui_kit::component::diff::{DiffFile, DiffFileStatus};
use gpui_kit::{Hsla, SharedString};

use crate::ui::change_colors;

#[derive(Debug, Clone, PartialEq)]
pub enum FileChange {
    Added,
    Modified,
    Deleted,
    Renamed { from: SharedString },
    Copied { from: SharedString },
}

impl FileChange {
    fn of(file: &DiffFile) -> Option<Self> {
        let from = || file.original_path().cloned();
        match file.status() {
            DiffFileStatus::Added => Some(Self::Added),
            DiffFileStatus::Modified => Some(Self::Modified),
            DiffFileStatus::Deleted => Some(Self::Deleted),
            DiffFileStatus::Renamed => from().map(|from| Self::Renamed { from }),
            DiffFileStatus::Copied => from().map(|from| Self::Copied { from }),
            DiffFileStatus::Unchanged | DiffFileStatus::Conflicted => None,
            _ => None,
        }
    }

    pub fn accessible_name_of(&self, name: &str) -> String {
        match self {
            Self::Added => format!("{name}, added"),
            Self::Modified => format!("{name}, modified"),
            Self::Deleted => format!("{name}, deleted"),
            Self::Renamed { from } => format!("{name}, renamed from {from}"),
            Self::Copied { from } => format!("{name}, copied from {from}"),
        }
    }

    pub fn color(&self, theme: &ThemeColor) -> Hsla {
        match self {
            Self::Added | Self::Copied { .. } => change_colors::added(theme),
            Self::Modified => change_colors::modified(theme),
            Self::Deleted => change_colors::removed(theme),
            Self::Renamed { .. } => change_colors::renamed(theme),
        }
    }

    fn then(&self, later: &Self) -> Self {
        match (self, later) {
            (Self::Deleted, Self::Added) => Self::Modified,
            _ => later.clone(),
        }
    }

    pub fn shown_path(&self, path: &SharedString) -> SharedString {
        match self {
            Self::Renamed { from } | Self::Copied { from } => format!("{from} → {path}").into(),
            Self::Added | Self::Modified | Self::Deleted => path.clone(),
        }
    }
}

#[derive(Debug, Default)]
pub struct FileChanges(HashMap<SharedString, FileChange>);

impl FileChanges {
    pub fn of(files: &[DiffFile]) -> Self {
        let mut changes = HashMap::new();
        for file in files {
            let Some(change) = FileChange::of(file) else {
                continue;
            };
            changes
                .entry(file.path().clone())
                .and_modify(|earlier: &mut FileChange| *earlier = earlier.then(&change))
                .or_insert(change);
        }
        Self(changes)
    }

    pub fn get(&self, path: &str) -> Option<&FileChange> {
        self.0.get(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY_CHANGE: &str = include_str!("../../tests/fixtures/every-file-change.patch");

    fn changes() -> FileChanges {
        FileChanges::of(&DiffFile::parse(EVERY_CHANGE).unwrap())
    }

    #[test]
    fn a_new_file_is_added() {
        assert_eq!(
            changes().get("crates/daemon/src/socket.rs"),
            Some(&FileChange::Added)
        );
    }

    #[test]
    fn a_changed_file_is_modified() {
        assert_eq!(
            changes().get("crates/daemon/src/main.rs"),
            Some(&FileChange::Modified)
        );
    }

    #[test]
    fn a_deleted_file_is_deleted_under_its_old_path() {
        assert_eq!(
            changes().get("crates/daemon/src/legacy.rs"),
            Some(&FileChange::Deleted)
        );
    }

    #[test]
    fn a_renamed_file_is_renamed_from_its_old_path() {
        assert_eq!(
            changes().get("crates/cli/src/connect.rs"),
            Some(&FileChange::Renamed {
                from: "crates/cli/src/client.rs".into()
            })
        );
    }

    #[test]
    fn a_copied_file_is_copied_from_its_source() {
        let copy =
            "diff --git a/a.rs b/b.rs\nsimilarity index 100%\ncopy from a.rs\ncopy to b.rs\n";

        assert_eq!(
            FileChanges::of(&DiffFile::parse(copy).unwrap()).get("b.rs"),
            Some(&FileChange::Copied {
                from: "a.rs".into()
            })
        );
    }

    #[test]
    fn a_file_deleted_and_added_again_in_one_patch_is_modified() {
        let type_change = "diff --git a/link b/link\ndeleted file mode 120000\n--- a/link\n+++ /dev/null\n@@ -1 +0,0 @@\n-target\n\\ No newline at end of file\ndiff --git a/link b/link\nnew file mode 100644\n--- /dev/null\n+++ b/link\n@@ -0,0 +1 @@\n+contents\n";

        assert_eq!(
            FileChanges::of(&DiffFile::parse(type_change).unwrap()).get("link"),
            Some(&FileChange::Modified)
        );
    }

    #[test]
    fn every_file_of_a_patch_is_marked() {
        let files = DiffFile::parse(EVERY_CHANGE).unwrap();
        let changes = FileChanges::of(&files);

        assert!(files.iter().all(|file| changes.get(file.path()).is_some()));
    }

    #[test]
    fn a_renamed_file_is_named_and_shown_with_its_old_path() {
        let renamed = FileChange::Renamed {
            from: "src/old.rs".into(),
        };

        assert_eq!(
            renamed.accessible_name_of("new.rs"),
            "new.rs, renamed from src/old.rs"
        );
        assert_eq!(
            renamed.shown_path(&"src/new.rs".into()).as_ref(),
            "src/old.rs → src/new.rs"
        );
    }

    #[test]
    fn a_copied_file_is_named_with_its_source() {
        let copied = FileChange::Copied {
            from: "src/a.rs".into(),
        };

        assert_eq!(
            copied.accessible_name_of("b.rs"),
            "b.rs, copied from src/a.rs"
        );
    }

    #[test]
    fn a_file_that_stays_put_is_shown_by_its_path_alone() {
        assert_eq!(
            FileChange::Modified
                .shown_path(&"src/lib.rs".into())
                .as_ref(),
            "src/lib.rs"
        );
    }
}
