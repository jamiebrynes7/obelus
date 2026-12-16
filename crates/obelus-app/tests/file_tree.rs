use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::test::{TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, ElementId, MouseButton, Pixels, Role, TestAppContext, Window,
    point, px,
};
use obelus_app::Config;
use obelus_app::test_support::listed_titles;
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::{annotate_session, review_filing};
use obelus_protocol::{NewSession, SessionId};
use obelusd::test_support::TestDaemon;

const TWO_FILES: &str = include_str!("fixtures/two-files.patch");
const EVERY_FILE_CHANGE: &str = include_str!("fixtures/every-file-change.patch");
const ACROSS_FOLDERS: &str = include_str!("fixtures/across-folders.patch");
const EVERY_ACROSS_FOLDERS_ROW: [&str; 9] = [
    "crates",
    "cli",
    "src",
    "connect.rs, modified",
    "daemon",
    "src",
    "main.rs, modified",
    "socket.rs, modified",
    "README.md, modified",
];
const PAST_TOOLTIP_SHOW_DELAY: Duration = Duration::from_secs(1);
const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);

fn file_session(daemon: &TestDaemon, session: NewSession) -> SessionId {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .create(session)
        .unwrap()
}

fn file_patch(daemon: &TestDaemon, title: &str, patch: &str) -> SessionId {
    file_session(
        daemon,
        NewSession {
            filing: review_filing(title, "/repos/alpha"),
            snapshot: patch.to_owned(),
            description: None,
            attachments: Vec::new(),
        },
    )
}

fn start_app(daemon: &TestDaemon, cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.executor().allow_parking();
    let config = Config {
        home: daemon.home(),
        user_home: None,
        reconnect_interval: RECONNECT_INTERVAL,
    };
    obelus_app::test_support::start_and_wait_for_window(&config, cx)
}

fn wait_until(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    what: &str,
    mut condition: impl FnMut(&mut Window, &mut App) -> bool,
) {
    let give_up_at = Instant::now() + UI_DEADLINE;
    loop {
        cx.run_until_parked();
        let met = cx
            .update_window(window, |_, window, cx| {
                window.render_frame(cx);
                condition(window, cx)
            })
            .unwrap();
        if met {
            return;
        }
        assert!(
            Instant::now() < give_up_at,
            "timed out waiting until {what}"
        );
        thread::sleep(UI_POLL);
    }
}

fn open(cx: &mut TestAppContext, window: AnyWindowHandle, id: &SessionId, title: &str) {
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window).iter().any(|listed| listed == title)
    });
    cx.update_window(window, |_, window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })
    .unwrap();
}

fn tree_rows(window: &Window) -> Vec<String> {
    window
        .find_all_by_role(Role::TreeItem)
        .iter()
        .map(|row| row.label().unwrap().to_owned())
        .collect()
}

fn click_tree_row(cx: &mut TestAppContext, window: AnyWindowHandle, label: &str) {
    cx.update_window(window, |_, window, cx| {
        let row = window
            .find_all_by_role(Role::TreeItem)
            .into_iter()
            .find(|row| row.label() == Some(label))
            .unwrap_or_else(|| panic!("no tree row is labelled {label}"));
        let at = row.bounds().center();
        window.pointer_down(at, MouseButton::Left, cx);
        window.pointer_up(at, MouseButton::Left, cx);
    })
    .unwrap();
}

fn hover_tree_row(cx: &mut TestAppContext, window: AnyWindowHandle, label: &str) {
    cx.update_window(window, |_, window, cx| {
        let row = window
            .find_all_by_role(Role::TreeItem)
            .into_iter()
            .find(|row| row.label() == Some(label))
            .unwrap_or_else(|| panic!("no tree row is labelled {label}"));
        window.pointer_move(row.bounds().center(), None, cx);
    })
    .unwrap();
}

fn full_path_shown(window: &Window) -> Option<String> {
    window
        .try_find("file-tree-full-path")
        .and_then(|tooltip| tooltip.label().map(str::to_owned))
}

fn click(cx: &mut TestAppContext, window: AnyWindowHandle, id: &'static str) {
    cx.update_window(window, |_, window, cx| window.click(id, cx))
        .unwrap();
}

fn file_tree_width(window: &Window) -> Pixels {
    window.find("file-tree").bounds().size.width
}

fn drag_file_tree_edge_to(cx: &mut TestAppContext, window: AnyWindowHandle, width: Pixels) {
    cx.update_window(window, |_, window, cx| {
        let tree = window.find("file-tree").bounds();
        let y = tree.center().y;
        window.drag(
            point(tree.right() - px(2.), y),
            point(tree.left() + width, y),
            cx,
        );
    })
    .unwrap();
}

fn added_file(path: &str, lines: usize) -> String {
    let body: String = (1..=lines).map(|line| format!("+line {line}\n")).collect();
    format!(
        "diff --git a/{path} b/{path}\nnew file mode 100644\n--- /dev/null\n+++ b/{path}\n@@ -0,0 +1,{lines} @@\n{body}"
    )
}

#[gpui_kit::test]
fn opening_a_diff_lists_its_files_in_a_tree_of_their_folders(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Two files", TWO_FILES);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Two files");

    wait_until(cx, window, "the file tree lists the files", |window, _| {
        tree_rows(window) == ["src", "queue.rs, modified", "notes.txt, added"]
    });
}

#[gpui_kit::test]
fn a_markdown_doc_has_no_file_tree(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_session(&daemon, annotate_session("Plan", "/repos/alpha"));
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Plan");

    wait_until(cx, window, "the doc is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    });
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("file-tree").is_none());
    })
    .unwrap();
}

#[gpui_kit::test]
fn selecting_a_file_in_the_tree_scrolls_the_diff_to_it(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let patch = added_file("long.txt", 300) + &added_file("short.txt", 1);
    let id = file_patch(&daemon, "Long diff", &patch);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Long diff");
    wait_until(cx, window, "the first file is shown", |window, _| {
        window.try_find_by_label("Collapse long.txt").is_some()
            && window.try_find_by_label("Collapse short.txt").is_none()
    });

    click_tree_row(cx, window, "short.txt, added");

    wait_until(
        cx,
        window,
        "the diff is scrolled to short.txt",
        |window, _| window.try_find_by_label("Collapse short.txt").is_some(),
    );
}

#[gpui_kit::test]
fn moving_the_tree_selection_with_the_keyboard_scrolls_the_diff_to_the_file(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let patch = added_file("long.txt", 300) + &added_file("short.txt", 1);
    let id = file_patch(&daemon, "Long diff", &patch);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Long diff");
    wait_until(
        cx,
        window,
        "the file tree and the start of long.txt are shown",
        |window, _| {
            tree_rows(window) == ["long.txt, added", "short.txt, added"]
                && shows_second_line_of_long_txt(window)
        },
    );
    click_tree_row(cx, window, "short.txt, added");
    wait_until(
        cx,
        window,
        "the diff is scrolled past the start of long.txt",
        |window, _| !shows_second_line_of_long_txt(window),
    );

    cx.update_window(window, |_, window, cx| window.press("up", cx))
        .unwrap();

    wait_until(cx, window, "the diff is back at long.txt", |window, _| {
        shows_second_line_of_long_txt(window)
    });
}

fn shows_second_line_of_long_txt(window: &Window) -> bool {
    window.try_find_by_label("Select Modified line 2").is_some()
}

#[gpui_kit::test]
fn the_file_tree_hides_to_a_strip_and_comes_back_for_every_diff(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let first = file_patch(&daemon, "First", TWO_FILES);
    let second = file_patch(&daemon, "Second", TWO_FILES);
    let window = start_app(&daemon, cx);
    open(cx, window, &first, "First");
    wait_until(cx, window, "the file tree is shown", |window, _| {
        !tree_rows(window).is_empty()
    });
    drag_file_tree_edge_to(cx, window, px(320.));
    wait_until(cx, window, "the file tree is 320px wide", |window, _| {
        file_tree_width(window) == px(320.)
    });

    click(cx, window, "hide-file-tree");
    wait_until(
        cx,
        window,
        "the file tree is hidden to a strip",
        |window, _| {
            tree_rows(window).is_empty()
                && window.try_find_by_label("Show files").is_some()
                && file_tree_width(window) < px(320.)
        },
    );

    open(cx, window, &second, "Second");
    wait_until(
        cx,
        window,
        "the next diff keeps the tree hidden",
        |window, _| {
            window.try_find_by_label("Collapse notes.txt").is_some()
                && tree_rows(window).is_empty()
                && window.try_find_by_label("Show files").is_some()
        },
    );

    click(cx, window, "show-file-tree");
    wait_until(cx, window, "the file tree is back", |window, _| {
        tree_rows(window) == ["src", "queue.rs, modified", "notes.txt, added"]
            && file_tree_width(window) == px(320.)
    });
}

#[gpui_kit::test]
fn dragging_the_file_tree_edge_resizes_it_within_its_bounds(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Two files", TWO_FILES);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Two files");
    wait_until(cx, window, "the file tree is shown", |window, _| {
        !tree_rows(window).is_empty()
    });

    drag_file_tree_edge_to(cx, window, px(320.));
    wait_until(cx, window, "the file tree is 320px wide", |window, _| {
        file_tree_width(window) == px(320.)
    });

    drag_file_tree_edge_to(cx, window, px(40.));
    wait_until(
        cx,
        window,
        "the file tree is at its narrowest",
        |window, _| file_tree_width(window) == px(160.),
    );

    drag_file_tree_edge_to(cx, window, px(900.));
    wait_until(cx, window, "the file tree is at its widest", |window, _| {
        file_tree_width(window) == px(480.)
    });
}

#[gpui_kit::test]
fn hovering_a_file_row_shows_its_full_path(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Two files", TWO_FILES);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Two files");
    wait_until(cx, window, "the file tree is shown", |window, _| {
        !tree_rows(window).is_empty()
    });

    hover_tree_row(cx, window, "queue.rs, modified");
    cx.executor().advance_clock(PAST_TOOLTIP_SHOW_DELAY);

    wait_until(
        cx,
        window,
        "the full path of queue.rs is shown",
        |window, _| full_path_shown(window).as_deref() == Some("src/queue.rs"),
    );
}

#[gpui_kit::test]
fn hovering_a_folder_row_shows_its_path_with_a_trailing_slash(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Two files", TWO_FILES);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Two files");
    wait_until(cx, window, "the file tree is shown", |window, _| {
        !tree_rows(window).is_empty()
    });

    hover_tree_row(cx, window, "src");
    cx.executor().advance_clock(PAST_TOOLTIP_SHOW_DELAY);

    wait_until(cx, window, "the path of src is shown", |window, _| {
        full_path_shown(window).as_deref() == Some("src/")
    });
}

#[gpui_kit::test]
fn each_file_row_is_marked_and_labelled_with_how_the_patch_changed_it(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Every change", EVERY_FILE_CHANGE);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Every change");

    wait_until(cx, window, "every file is marked", |window, _| {
        window.find_all("file-change").len() == 4
            && tree_rows(window)
                == [
                    "crates",
                    "cli",
                    "src",
                    "connect.rs, renamed from crates/cli/src/client.rs",
                    "daemon",
                    "src",
                    "legacy.rs, deleted",
                    "main.rs, modified",
                    "socket.rs, added",
                ]
    });
}

#[gpui_kit::test]
fn hovering_a_renamed_file_row_shows_its_old_and_new_paths(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Every change", EVERY_FILE_CHANGE);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Every change");
    wait_until(cx, window, "the file tree is shown", |window, _| {
        !tree_rows(window).is_empty()
    });

    hover_tree_row(
        cx,
        window,
        "connect.rs, renamed from crates/cli/src/client.rs",
    );
    cx.executor().advance_clock(PAST_TOOLTIP_SHOW_DELAY);

    wait_until(
        cx,
        window,
        "the old and new paths are shown",
        |window, _| {
            full_path_shown(window).as_deref()
                == Some("crates/cli/src/client.rs → crates/cli/src/connect.rs")
        },
    );
}

fn filter_files(cx: &mut TestAppContext, window: AnyWindowHandle, text: &str) {
    cx.update_window(window, |_, window, cx| {
        window.click("file-filter", cx);
        window.input(text, cx);
    })
    .unwrap();
}

fn clear_file_filter(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.update_window(window, |_, window, cx| {
        window.click("file-filter", cx);
        window.press("cmd-a", cx);
        window.press("backspace", cx);
    })
    .unwrap();
}

fn open_across_folders(cx: &mut TestAppContext, daemon: &TestDaemon) -> AnyWindowHandle {
    let id = file_patch(daemon, "Across folders", ACROSS_FOLDERS);
    let window = start_app(daemon, cx);
    open(cx, window, &id, "Across folders");
    wait_until(cx, window, "the whole file tree is shown", |window, _| {
        tree_rows(window) == EVERY_ACROSS_FOLDERS_ROW
    });
    window
}

#[gpui_kit::test]
fn filtering_narrows_the_tree_to_matching_files_and_their_folders(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_across_folders(cx, &daemon);

    filter_files(cx, window, "SOCK");

    wait_until(cx, window, "only socket.rs is left", |window, _| {
        tree_rows(window) == ["crates", "daemon", "src", "socket.rs, modified"]
    });
}

#[gpui_kit::test]
fn the_filter_matches_folders_in_the_path_as_well_as_names(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_across_folders(cx, &daemon);

    filter_files(cx, window, "daemon/");

    wait_until(cx, window, "the daemon's files are left", |window, _| {
        tree_rows(window)
            == [
                "crates",
                "daemon",
                "src",
                "main.rs, modified",
                "socket.rs, modified",
            ]
    });
}

#[gpui_kit::test]
fn filtering_opens_a_collapsed_folder_to_show_its_matches(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_across_folders(cx, &daemon);
    click_tree_row(cx, window, "daemon");
    wait_until(cx, window, "the daemon folder is collapsed", |window, _| {
        !tree_rows(window)
            .iter()
            .any(|row| row == "socket.rs, modified")
    });

    filter_files(cx, window, "sock");

    wait_until(cx, window, "socket.rs shows again", |window, _| {
        tree_rows(window) == ["crates", "daemon", "src", "socket.rs, modified"]
    });
}

fn tick(cx: &mut TestAppContext, window: AnyWindowHandle, path: &str) {
    cx.update_window(window, |_, window, cx| {
        let at = window
            .find_by_label(&format!("Reviewed {path}"))
            .bounds()
            .center();
        window.pointer_down(at, MouseButton::Left, cx);
        window.pointer_up(at, MouseButton::Left, cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn ticking_a_file_leaves_a_collapsed_folder_collapsed(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_across_folders(cx, &daemon);
    click_tree_row(cx, window, "daemon");
    wait_until(cx, window, "the daemon folder is collapsed", |window, _| {
        tree_rows(window)
            == [
                "crates",
                "cli",
                "src",
                "connect.rs, modified",
                "daemon",
                "README.md, modified",
            ]
    });

    tick(cx, window, "README.md");

    wait_until(
        cx,
        window,
        "README.md is announced reviewed with the daemon folder still collapsed",
        |window, _| {
            tree_rows(window)
                == [
                    "crates",
                    "cli",
                    "src",
                    "connect.rs, modified",
                    "daemon",
                    "README.md, modified, reviewed",
                ]
        },
    );
}

#[gpui_kit::test]
fn ticking_a_file_leaves_the_selected_file_selected(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_across_folders(cx, &daemon);
    click_tree_row(cx, window, "socket.rs, modified");
    wait_until(cx, window, "socket.rs is selected", |window, _| {
        selected_rows(window) == ["socket.rs, modified"]
    });

    tick(cx, window, "crates/daemon/src/socket.rs");

    wait_until(
        cx,
        window,
        "socket.rs is announced reviewed and still selected",
        |window, _| selected_rows(window) == ["socket.rs, modified, reviewed"],
    );
}

fn selected_rows(window: &Window) -> Vec<String> {
    window
        .find_all_by_role(Role::TreeItem)
        .iter()
        .filter(|row| row.selected() == Some(true))
        .map(|row| row.label().unwrap().to_owned())
        .collect()
}

#[gpui_kit::test]
fn the_selected_file_stays_selected_while_it_still_matches(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_across_folders(cx, &daemon);
    click_tree_row(cx, window, "socket.rs, modified");
    wait_until(cx, window, "socket.rs is selected", |window, _| {
        selected_rows(window) == ["socket.rs, modified"]
    });

    filter_files(cx, window, "sock");

    wait_until(
        cx,
        window,
        "socket.rs is still selected in the narrowed tree",
        |window, _| {
            tree_rows(window) == ["crates", "daemon", "src", "socket.rs, modified"]
                && selected_rows(window) == ["socket.rs, modified"]
        },
    );
}

#[gpui_kit::test]
fn clearing_the_filter_restores_the_whole_tree(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_across_folders(cx, &daemon);
    filter_files(cx, window, "readme");
    wait_until(cx, window, "only README.md is left", |window, _| {
        tree_rows(window) == ["README.md, modified"]
    });

    clear_file_filter(cx, window);

    wait_until(cx, window, "the whole tree is back", |window, _| {
        tree_rows(window) == EVERY_ACROSS_FOLDERS_ROW
    });
}

#[gpui_kit::test]
fn a_filter_nothing_matches_says_so(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_across_folders(cx, &daemon);

    filter_files(cx, window, "nowhere");

    wait_until(cx, window, "the tree says nothing matches", |window, _| {
        tree_rows(window).is_empty() && window.try_find("no-matching-files").is_some()
    });
}

#[gpui_kit::test]
fn the_filter_leaves_every_file_in_the_diff(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_across_folders(cx, &daemon);

    filter_files(cx, window, "readme");

    wait_until(
        cx,
        window,
        "the tree is filtered but the diff is not",
        |window, _| {
            tree_rows(window) == ["README.md, modified"]
                && window
                    .try_find_by_label("Collapse crates/daemon/src/socket.rs")
                    .is_some()
        },
    );
}

#[gpui_kit::test]
fn selecting_a_filtered_file_scrolls_the_diff_to_it(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let patch = added_file("long.txt", 300) + &added_file("short.txt", 1);
    let id = file_patch(&daemon, "Long diff", &patch);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Long diff");
    wait_until(cx, window, "the file tree is shown", |window, _| {
        tree_rows(window) == ["long.txt, added", "short.txt, added"]
    });
    filter_files(cx, window, "short");
    wait_until(cx, window, "only short.txt is left", |window, _| {
        tree_rows(window) == ["short.txt, added"]
    });

    click_tree_row(cx, window, "short.txt, added");

    wait_until(
        cx,
        window,
        "the diff is scrolled to short.txt",
        |window, _| window.try_find_by_label("Collapse short.txt").is_some(),
    );
}

#[gpui_kit::test]
fn the_filter_starts_empty_for_every_diff(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let first = file_patch(&daemon, "First", TWO_FILES);
    let second = file_patch(&daemon, "Second", TWO_FILES);
    let window = start_app(&daemon, cx);
    open(cx, window, &first, "First");
    wait_until(cx, window, "the file tree is shown", |window, _| {
        !tree_rows(window).is_empty()
    });
    filter_files(cx, window, "notes");
    wait_until(cx, window, "only notes.txt is left", |window, _| {
        tree_rows(window) == ["notes.txt, added"]
    });

    open(cx, window, &second, "Second");

    wait_until(cx, window, "the next diff shows every file", |window, _| {
        window.try_find_by_label("Collapse notes.txt").is_some()
            && tree_rows(window) == ["src", "queue.rs, modified", "notes.txt, added"]
    });
}
