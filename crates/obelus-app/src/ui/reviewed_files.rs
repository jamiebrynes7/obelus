use std::collections::BTreeSet;

use gpui_kit::SharedString;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ReviewedFiles(BTreeSet<SharedString>);

impl ReviewedFiles {
    pub fn contains(&self, path: &str) -> bool {
        self.0.contains(path)
    }

    pub fn mark(&mut self, path: SharedString, reviewed: bool) {
        if reviewed {
            self.0.insert(path);
        } else {
            self.0.remove(&path);
        }
    }

    pub fn paths(&self) -> impl Iterator<Item = &SharedString> {
        self.0.iter()
    }

    pub fn progress_through(&self, paths: &[SharedString]) -> SharedString {
        let files: BTreeSet<&SharedString> = paths.iter().collect();
        let reviewed = files.iter().filter(|path| self.contains(path)).count();
        format!("{reviewed} / {} reviewed", files.len()).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(paths: &[&'static str]) -> Vec<SharedString> {
        paths.iter().copied().map(SharedString::from).collect()
    }

    #[test]
    fn a_file_is_reviewed_once_marked_and_not_once_unmarked() {
        let mut reviewed = ReviewedFiles::default();
        reviewed.mark("src/lib.rs".into(), true);
        assert!(reviewed.contains("src/lib.rs"));
        reviewed.mark("src/lib.rs".into(), false);
        assert!(!reviewed.contains("src/lib.rs"));
    }

    #[test]
    fn marking_a_file_reviewed_twice_counts_it_once() {
        let mut reviewed = ReviewedFiles::default();
        reviewed.mark("src/lib.rs".into(), true);
        reviewed.mark("src/lib.rs".into(), true);
        assert_eq!(
            reviewed.progress_through(&paths(&["src/lib.rs", "README.md"])),
            "1 / 2 reviewed"
        );
    }

    #[test]
    fn a_path_the_patch_lists_twice_counts_as_one_file() {
        let mut reviewed = ReviewedFiles::default();
        reviewed.mark("src/lib.rs".into(), true);
        assert_eq!(
            reviewed.progress_through(&paths(&["src/lib.rs", "src/lib.rs", "README.md"])),
            "1 / 2 reviewed"
        );
    }

    #[test]
    fn progress_counts_only_the_files_it_is_measured_against() {
        let mut reviewed = ReviewedFiles::default();
        reviewed.mark("src/lib.rs".into(), true);
        reviewed.mark("gone.rs".into(), true);
        assert_eq!(
            reviewed.progress_through(&paths(&["src/lib.rs", "README.md", "Cargo.toml"])),
            "1 / 3 reviewed"
        );
    }
}
