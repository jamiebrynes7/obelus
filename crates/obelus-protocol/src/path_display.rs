use std::path::Path;

pub fn display_path(path: &Path, user_home: Option<&Path>) -> String {
    let Some(relative) = user_home
        .filter(|user_home| user_home.is_absolute())
        .and_then(|user_home| path.strip_prefix(user_home).ok())
    else {
        return path.display().to_string();
    };
    if relative.as_os_str().is_empty() {
        "~".to_owned()
    } else {
        format!("~/{}", relative.display())
    }
}

pub fn group_name(group: &Path) -> String {
    group
        .file_name()
        .unwrap_or(group.as_os_str())
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_is_named_by_its_last_component() {
        for (group, expected) in [
            ("/Users/jo/repos/alpha", "alpha"),
            ("/repos/alpha/", "alpha"),
            ("/", "/"),
        ] {
            assert_eq!(group_name(Path::new(group)), expected, "{group}");
        }
    }

    #[test]
    fn a_path_under_home_reads_from_the_tilde() {
        let home = Path::new("/Users/jo");
        for (path, expected) in [
            ("/Users/jo/repos/alpha", "~/repos/alpha"),
            ("/Users/jo", "~"),
            ("/Users/jo/", "~"),
            ("/Users/joanna/repos", "/Users/joanna/repos"),
            ("/repos/alpha", "/repos/alpha"),
        ] {
            assert_eq!(
                display_path(Path::new(path), Some(home)),
                expected,
                "{path}"
            );
        }
    }

    #[test]
    fn a_home_with_a_trailing_slash_still_abbreviates() {
        assert_eq!(
            display_path(Path::new("/Users/jo/repos"), Some(Path::new("/Users/jo/"))),
            "~/repos"
        );
    }

    #[test]
    fn an_empty_or_relative_home_is_no_home() {
        for user_home in ["", "jo"] {
            assert_eq!(
                display_path(Path::new("/repos/alpha"), Some(Path::new(user_home))),
                "/repos/alpha",
                "{user_home:?}"
            );
        }
    }

    #[test]
    fn a_path_shows_in_full_without_a_home() {
        assert_eq!(
            display_path(Path::new("/Users/jo/repos/alpha"), None),
            "/Users/jo/repos/alpha"
        );
    }
}
