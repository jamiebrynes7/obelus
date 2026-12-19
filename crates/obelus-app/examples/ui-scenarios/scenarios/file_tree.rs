use std::time::Duration;

use gpui_kit::test::{TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{MouseButton, Role, Window};
use obelus_app::test_support::{listed_titles, session_row_id};
use obelus_diff::DiffSide;
use obelus_diff::test_support::{diff_file_id, diff_row_id, line_number_id};
use obelus_protocol::NewSession;
use obelus_protocol::test_support::review_filing;

use crate::harness::Harness;
use crate::scenarios::Scenario;

const ACROSS_FOLDERS_PATCH: &str = include_str!("../../../tests/fixtures/across-folders.patch");
const ACROSS_FOLDERS_FIRST_FILE: &str = "crates/cli/src/connect.rs";
const ACROSS_FOLDERS_LEADING_FILES_REVIEWED: [&str; 2] =
    [ACROSS_FOLDERS_FIRST_FILE, "crates/daemon/src/main.rs"];
const PAST_TOOLTIP_SHOW_DELAY: Duration = Duration::from_secs(1);
const PAST_TICK_ANIMATION: Duration = Duration::from_secs(1);
const MIGRATION_ROW: &str = "rename_session_snapshot_columns_to_patch.rs, modified";
const MIGRATION_PATH: &str = "crates/obelus-daemon/src/session_store/persistence/migrations/rename_session_snapshot_columns_to_patch.rs";
const EVERY_FILE_CHANGE_PATCH: &str =
    include_str!("../../../tests/fixtures/every-file-change.patch");
const RENAMED_PATHS: &str = "crates/cli/src/client.rs → crates/cli/src/connect.rs";
const RENAMED_ROW: &str = "connect.rs, renamed from crates/cli/src/client.rs";
const LONG_NAMES_PATCH: &str = include_str!("../../../tests/fixtures/long-names.patch");

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "review-file-tree",
        run: review_file_tree,
    },
    Scenario {
        name: "review-file-tree-file-selected",
        run: review_file_tree_file_selected,
    },
    Scenario {
        name: "review-file-tree-filtered",
        run: review_file_tree_filtered,
    },
    Scenario {
        name: "review-file-tree-no-match",
        run: review_file_tree_no_match,
    },
    Scenario {
        name: "review-file-tree-hidden",
        run: review_file_tree_hidden,
    },
    Scenario {
        name: "review-file-tree-overflowing-name",
        run: review_file_tree_overflowing_name,
    },
    Scenario {
        name: "review-file-tree-full-path-on-hover",
        run: review_file_tree_full_path_on_hover,
    },
    Scenario {
        name: "review-file-tree-file-changes",
        run: review_file_tree_file_changes,
    },
    Scenario {
        name: "review-file-tree-renamed-file-on-hover",
        run: review_file_tree_renamed_file_on_hover,
    },
    Scenario {
        name: "review-file-tree-files-reviewed",
        run: review_file_tree_files_reviewed,
    },
    Scenario {
        name: "split-diff-files-reviewed",
        run: split_diff_files_reviewed,
    },
];

fn review_file_tree(harness: &mut Harness) -> anyhow::Result<()> {
    review_files(
        harness,
        ACROSS_FOLDERS_PATCH.to_owned(),
        ACROSS_FOLDERS_FIRST_FILE,
        9,
    )
}

fn review_files(
    harness: &mut Harness,
    patch: String,
    first_file: &str,
    tree_items: usize,
) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing("Report a socket obelusd cannot bind", "/repos/obelus"),
        snapshot: patch,
        description: None,
        attachments: Vec::new(),
    })?;
    harness.wait_until("the session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(session_row_id(&id), cx);
    })?;
    let collapse_label = format!("Collapse {first_file}");
    harness.wait_until("the diff and its file tree are shown", |window, _| {
        window.try_find_by_label(&collapse_label).is_some()
            && window.find_all_by_role(Role::TreeItem).len() == tree_items
    })
}

fn added_file(path: &str, lines: usize) -> String {
    let body: String = (1..=lines).map(|line| format!("+line {line}\n")).collect();
    format!(
        "diff --git a/{path} b/{path}\nnew file mode 100644\n--- /dev/null\n+++ b/{path}\n@@ -0,0 +1,{lines} @@\n{body}"
    )
}

fn review_file_tree_files_reviewed(harness: &mut Harness) -> anyhow::Result<()> {
    review_file_tree(harness)?;
    for path in ACROSS_FOLDERS_LEADING_FILES_REVIEWED {
        harness.update_window(|window, cx| {
            let tickbox = window
                .find_by_label(&format!("Reviewed {path}"))
                .bounds()
                .center();
            window.pointer_down(tickbox, MouseButton::Left, cx);
            window.pointer_up(tickbox, MouseButton::Left, cx);
        })?;
    }
    harness.advance_clock(PAST_TICK_ANIMATION);
    harness.wait_until("two files are reviewed and collapsed", |window, _| {
        window.find_all("file-reviewed-mark").len() == 2
            && window
                .try_find_by_label("Expand crates/daemon/src/main.rs")
                .is_some()
            && window.try_find_by_label("2 / 4 reviewed").is_some()
    })
}

fn split_diff_files_reviewed(harness: &mut Harness) -> anyhow::Result<()> {
    review_file_tree_files_reviewed(harness)?;
    harness.update_window(|window, cx| window.click("split-diff", cx))?;
    let first_file_left_unreviewed = diff_file_id(ACROSS_FOLDERS_LEADING_FILES_REVIEWED.len());
    harness.wait_until("the diff is shown in split mode", |window, _| {
        window
            .within(first_file_left_unreviewed.clone())
            .within(diff_row_id(DiffSide::Original, 0))
            .try_find(line_number_id(0))
            .is_some()
    })
}

fn review_file_tree_file_selected(harness: &mut Harness) -> anyhow::Result<()> {
    let taller_than_the_window =
        ACROSS_FOLDERS_PATCH.to_owned() + &added_file("crates/daemon/src/bind_error.rs", 40);
    review_files(
        harness,
        taller_than_the_window,
        ACROSS_FOLDERS_FIRST_FILE,
        10,
    )?;
    let readme_header_shown =
        |window: &Window| window.try_find_by_label("Collapse README.md").is_some();
    anyhow::ensure!(
        !harness.update_window(|window, _| readme_header_shown(window))?,
        "README.md's header is already in view before it is selected"
    );
    harness.update_window(|window, cx| {
        let readme = window
            .find_all_by_role(Role::TreeItem)
            .into_iter()
            .find(|row| row.label() == Some("README.md, modified"))
            .expect("README.md is in the file tree")
            .bounds()
            .center();
        window.pointer_down(readme, MouseButton::Left, cx);
        window.pointer_up(readme, MouseButton::Left, cx);
    })?;
    harness.wait_until("the diff is scrolled to README.md", |window, _| {
        readme_header_shown(window)
    })
}

fn filter_files(harness: &mut Harness, text: &str) -> anyhow::Result<()> {
    harness.update_window(|window, cx| {
        window.click("file-filter", cx);
        window.input(text, cx);
    })
}

fn review_file_tree_filtered(harness: &mut Harness) -> anyhow::Result<()> {
    review_file_tree(harness)?;
    filter_files(harness, "daemon/")?;
    harness.wait_until("the tree is narrowed to the daemon's files", |window, _| {
        window.find_all_by_role(Role::TreeItem).len() == 5
    })
}

fn review_file_tree_no_match(harness: &mut Harness) -> anyhow::Result<()> {
    review_file_tree(harness)?;
    filter_files(harness, "nowhere")?;
    harness.wait_until("the tree says nothing matches", |window, _| {
        window.find_all_by_role(Role::TreeItem).is_empty()
            && window.try_find("no-matching-files").is_some()
    })
}

fn review_file_tree_hidden(harness: &mut Harness) -> anyhow::Result<()> {
    review_file_tree(harness)?;
    harness.update_window(|window, cx| window.click("hide-file-tree", cx))?;
    harness.wait_until("the file tree is hidden to a strip", |window, _| {
        window.find_all_by_role(Role::TreeItem).is_empty()
            && window.try_find_by_label("Show files").is_some()
    })
}

fn review_file_tree_overflowing_name(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing("Rename the snapshot column to patch", "/repos/obelus"),
        snapshot: LONG_NAMES_PATCH.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.wait_until("the session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(session_row_id(&id), cx);
    })?;
    harness.wait_until("the deeply nested file is in the file tree", |window, _| {
        window
            .find_all_by_role(Role::TreeItem)
            .iter()
            .any(|row| row.label() == Some(MIGRATION_ROW))
    })
}

fn review_file_tree_full_path_on_hover(harness: &mut Harness) -> anyhow::Result<()> {
    review_file_tree_overflowing_name(harness)?;
    harness.update_window(|window, cx| {
        let migration = window
            .find_all_by_role(Role::TreeItem)
            .into_iter()
            .find(|row| row.label() == Some(MIGRATION_ROW))
            .expect("the migration is in the file tree")
            .bounds()
            .center();
        window.pointer_move(migration, None, cx);
    })?;
    harness.advance_clock(PAST_TOOLTIP_SHOW_DELAY);
    harness.wait_until("the migration's full path is shown", |window, _| {
        window
            .try_find("file-tree-full-path")
            .is_some_and(|tooltip| tooltip.label() == Some(MIGRATION_PATH))
    })
}

fn review_file_tree_file_changes(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing("Split the socket out of obelusd", "/repos/obelus"),
        snapshot: EVERY_FILE_CHANGE_PATCH.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.wait_until("the session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(session_row_id(&id), cx);
    })?;
    harness.wait_until("every file in the tree is marked", |window, _| {
        window.find_all("file-change").len() == 4
    })
}

fn review_file_tree_renamed_file_on_hover(harness: &mut Harness) -> anyhow::Result<()> {
    review_file_tree_file_changes(harness)?;
    harness.update_window(|window, cx| {
        let renamed = window
            .find_all_by_role(Role::TreeItem)
            .into_iter()
            .find(|row| row.label() == Some(RENAMED_ROW))
            .expect("connect.rs is in the file tree")
            .bounds()
            .center();
        window.pointer_move(renamed, None, cx);
    })?;
    harness.advance_clock(PAST_TOOLTIP_SHOW_DELAY);
    harness.wait_until(
        "the renamed file's old and new paths are shown",
        |window, _| {
            window
                .try_find("file-tree-full-path")
                .is_some_and(|tooltip| tooltip.label() == Some(RENAMED_PATHS))
        },
    )
}
