use gpui_kit::test::{TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{ElementId, MouseButton, Role};
use obelus_protocol::NewSession;
use obelus_protocol::test_support::review_filing;

use crate::harness::Harness;
use crate::scenarios::Scenario;

const ACROSS_FOLDERS_PATCH: &str = include_str!("../../../tests/fixtures/across-folders.patch");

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
        name: "review-file-tree-hidden",
        run: review_file_tree_hidden,
    },
];

fn review_file_tree(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing("Report a socket obelusd cannot bind", "/repos/obelus"),
        snapshot: ACROSS_FOLDERS_PATCH.to_owned(),
    })?;
    harness.wait_until("the session is listed", |window, _| {
        window.find_all_by_role(Role::ListItem).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })?;
    harness.wait_until("the diff and its file tree are shown", |window, _| {
        window
            .try_find_by_label("Collapse crates/daemon/src/socket.rs")
            .is_some()
            && window.find_all_by_role(Role::TreeItem).len() == 9
    })
}

fn review_file_tree_file_selected(harness: &mut Harness) -> anyhow::Result<()> {
    review_file_tree(harness)?;
    harness.update_window(|window, cx| {
        let readme = window
            .find_all_by_role(Role::TreeItem)
            .into_iter()
            .find(|row| row.label() == Some("README.md"))
            .expect("README.md is in the file tree")
            .bounds()
            .center();
        window.pointer_down(readme, MouseButton::Left, cx);
        window.pointer_up(readme, MouseButton::Left, cx);
    })?;
    harness.wait_until("the diff is scrolled to README.md", |window, _| {
        window
            .try_find_by_label("Collapse crates/daemon/src/socket.rs")
            .is_none()
            && window.try_find_by_label("Collapse README.md").is_some()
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
