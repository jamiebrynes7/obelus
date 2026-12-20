use gpui_kit::base::test_support;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AnyWindowHandle, AppContext, Role, TestAppContext, Window, point, px};
use obelus_app::test_support::{
    listed_pending_groups, listed_titles, session_row_id, start_app, wait_until,
};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::annotate_filing;
use obelus_protocol::{NewSession, SessionId};
use obelusd::test_support::TestDaemon;

const EVERY_BLOCK: &str = include_str!("fixtures/every-block.md");

fn file_doc(daemon: &TestDaemon, title: &str, snapshot: &str) -> SessionId {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .create(NewSession {
            filing: annotate_filing(title, "/repos/alpha"),
            snapshot: snapshot.to_owned(),
            description: None,
            attachments: Vec::new(),
        })
        .unwrap()
}

fn click(cx: &mut TestAppContext, window: AnyWindowHandle, id: &SessionId) {
    cx.update_window(window, |_, window, cx| {
        window.click(session_row_id(id), cx);
    })
    .unwrap();
}

fn rendered_blocks(window: &Window) -> Vec<(Role, String)> {
    let Some(doc) = window.try_find("markdown-doc") else {
        return Vec::new();
    };
    let painted = test_support::texts(window);
    window
        .elements()
        .into_iter()
        .filter(|element| {
            element.path().starts_with(doc.path()) && element.path().len() == doc.path().len() + 1
        })
        .map(|element| {
            let text: Vec<&str> = painted
                .iter()
                .filter(|text| text.path().starts_with(element.path()))
                .map(|text| text.text().trim())
                .filter(|text| !text.is_empty())
                .collect();
            (element.role().unwrap(), text.join(" "))
        })
        .collect()
}

fn block(role: Role, painted: &str) -> (Role, String) {
    (role, painted.to_owned())
}

#[gpui_kit::test]
fn selecting_an_annotate_session_renders_each_block_of_its_doc(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_doc(&daemon, "Release plan", EVERY_BLOCK);
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window)
            .iter()
            .any(|listed| listed == "Release plan")
    });

    click(cx, window, &id);

    wait_until(cx, window, "the doc is rendered", |window, _| {
        !rendered_blocks(window).is_empty()
    });
    cx.update_window(window, |_, window, _| {
        assert_eq!(
            rendered_blocks(window),
            [
                block(Role::Heading, "Release plan"),
                block(Role::Paragraph, "Ship the queue before the diff view."),
                block(Role::ListItem, "File sessions"),
                block(Role::ListItem, "Decide them"),
                block(Role::Code, "fn main() {}"),
                block(Role::Table, "Step Owner Cut Ada"),
                block(Role::Blockquote, "Nothing ships on a Friday."),
            ]
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_doc_s_list_items_are_not_listed_as_sessions(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_doc(&daemon, "Release plan", EVERY_BLOCK);
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window) == ["Release plan"]
    });

    click(cx, window, &id);

    wait_until(
        cx,
        window,
        "the doc's list items are rendered",
        |window, _| {
            rendered_blocks(window)
                .iter()
                .any(|(role, _)| *role == Role::ListItem)
        },
    );
    cx.update_window(window, |_, window, _| {
        assert_eq!(listed_titles(window), ["Release plan"]);
        assert_eq!(listed_pending_groups(window).len(), 1);
    })
    .unwrap();
}

#[gpui_kit::test]
fn selecting_another_session_replaces_the_doc(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let first = file_doc(&daemon, "First", "# First doc\n");
    let second = file_doc(&daemon, "Second", "# Second doc\n\nMore.\n");
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the sessions are listed", |window, _| {
        listed_titles(window)
            .iter()
            .any(|listed| listed == "Second")
    });

    click(cx, window, &first);
    wait_until(cx, window, "the first doc is rendered", |window, _| {
        rendered_blocks(window) == [block(Role::Heading, "First doc")]
    });

    click(cx, window, &second);
    wait_until(cx, window, "the second doc is rendered", |window, _| {
        rendered_blocks(window)
            == [
                block(Role::Heading, "Second doc"),
                block(Role::Paragraph, "More."),
            ]
    });
}

#[gpui_kit::test]
fn the_comments_column_keeps_its_width_for_the_next_session_opened(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let first = file_doc(&daemon, "First", "# First doc\n");
    let second = file_doc(&daemon, "Second", "# Second doc\n");
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the sessions are listed", |window, _| {
        listed_titles(window)
            .iter()
            .any(|listed| listed == "Second")
    });
    click(cx, window, &first);
    wait_until(cx, window, "the first doc is rendered", |window, _| {
        rendered_blocks(window) == [block(Role::Heading, "First doc")]
    });
    show_comments(cx, window);

    cx.update_window(window, |_, window, cx| {
        let column = window.find("comments-column").bounds();
        let y = column.center().y;
        window.drag(
            point(column.left() + px(2.), y),
            point(column.right() - px(400.), y),
            cx,
        );
    })
    .unwrap();
    wait_until(cx, window, "the comments column is wider", |window, _| {
        window.find("comments-column").bounds().size.width == px(400.)
    });
    click(cx, window, &second);
    wait_until(cx, window, "the second doc is rendered", |window, _| {
        rendered_blocks(window) == [block(Role::Heading, "Second doc")]
    });
    show_comments(cx, window);

    wait_until(
        cx,
        window,
        "the column is at the same width",
        |window, _| window.find("comments-column").bounds().size.width == px(400.),
    );
}

fn show_comments(cx: &mut TestAppContext, window: AnyWindowHandle) {
    toggle_comments(cx, window, "show-comments");
}

fn toggle_comments(cx: &mut TestAppContext, window: AnyWindowHandle, toggle: &'static str) {
    cx.update_window(window, |_, window, cx| window.click(toggle, cx))
        .unwrap();
    wait_until(cx, window, "the comments column is toggled", |window, _| {
        comments_hidden(window) == (toggle == "hide-comments")
    });
}

fn comments_hidden(window: &Window) -> bool {
    window.try_find("show-comments").is_some()
}

#[gpui_kit::test]
fn opening_a_session_shows_the_comments_column_only_if_its_doc_lists_a_comment_even_a_blank_one(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let commented = file_doc(&daemon, "Commented", "# Commented doc\n");
    let uncommented = file_doc(&daemon, "Uncommented", "# Uncommented doc\n");
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the sessions are listed", |window, _| {
        listed_titles(window).len() == 2
    });
    click(cx, window, &commented);
    wait_until(cx, window, "the commented doc is rendered", |window, _| {
        rendered_blocks(window) == [block(Role::Heading, "Commented doc")]
    });
    cx.update_window(window, |_, window, cx| window.click(("block", 0usize), cx))
        .unwrap();
    wait_until(cx, window, "the comment opens the column", |window, _| {
        !comments_hidden(window)
    });

    click(cx, window, &uncommented);
    wait_until(
        cx,
        window,
        "the uncommented doc opens with the column collapsed",
        |window, _| {
            rendered_blocks(window) == [block(Role::Heading, "Uncommented doc")]
                && comments_hidden(window)
        },
    );
    click(cx, window, &commented);

    wait_until(
        cx,
        window,
        "the commented doc opens with the column shown",
        |window, _| {
            rendered_blocks(window) == [block(Role::Heading, "Commented doc")]
                && !comments_hidden(window)
        },
    );
}

#[gpui_kit::test]
fn nothing_is_shown_until_a_session_is_opened(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    file_doc(&daemon, "Release plan", EVERY_BLOCK);
    let window = start_app(daemon.home(), cx);

    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window)
            .iter()
            .any(|listed| listed == "Release plan")
    });

    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("no-open-session").is_some());
        assert!(rendered_blocks(window).is_empty());
    })
    .unwrap();
}

#[gpui_kit::test]
fn each_block_is_labelled_with_its_accessible_name(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_doc(
        &daemon,
        "Footnoted",
        "Queues need *care*.[^q]\n\n- one\n  - nested\n\n[^q]: Twice.\n",
    );
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window) == ["Footnoted"]
    });

    click(cx, window, &id);

    wait_until(cx, window, "the doc is rendered", |window, _| {
        rendered_blocks(window).len() == 4
    });
    cx.update_window(window, |_, window, _| {
        let labels: Vec<_> = (0..4_usize)
            .map(|index| window.find(("block", index)).label().map(str::to_owned))
            .collect();
        assert_eq!(
            labels,
            [
                Some("Queues need care.[^q]".to_owned()),
                Some("one".to_owned()),
                Some("nested".to_owned()),
                Some("[^q]: Twice.".to_owned()),
            ]
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn only_the_blocks_near_the_viewport_of_a_long_doc_are_drawn(cx: &mut TestAppContext) {
    const FAR_BLOCK: usize = 150;
    let daemon = TestDaemon::start();
    let doc: String = (0..=FAR_BLOCK)
        .map(|n| format!("Paragraph {n}.\n\n"))
        .collect();
    let id = file_doc(&daemon, "Long", &doc);
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window).len() == 1
    });
    click(cx, window, &id);

    wait_until(cx, window, "the top of the doc is drawn", |window, _| {
        window.try_find(("block", 0usize)).is_some()
    });
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find(("block", FAR_BLOCK)).is_none());
    })
    .unwrap();
    wait_until(
        cx,
        window,
        "the far block is drawn once scrolled to",
        |window, cx| {
            let drawn = window.try_find(("block", FAR_BLOCK)).is_some();
            if !drawn {
                window.scroll(
                    "markdown-doc",
                    gpui_kit::ScrollDelta::Pixels(point(px(0.), px(-2_000.))),
                    cx,
                );
            }
            drawn
        },
    );
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find(("block", 0usize)).is_none());
    })
    .unwrap();
}
