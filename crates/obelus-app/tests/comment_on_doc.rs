use std::time::Duration;

use gpui_kit::test::{TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, ElementId, MouseButton, Pixels, ScrollDelta, TestAppContext,
    Window, point, px,
};
use obelus_app::test_support::{
    AnnotationId, choose_verdict, listed_titles, session_row_id, start_app, wait_until,
};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::{annotate_filing, png_header};
use obelus_protocol::{
    AttachmentData, AttachmentDeclaration, AttachmentKind, NewSession, Ruling, SessionId, Verdict,
};
use obelusd::test_support::TestDaemon;
use serde_json::json;

const EVERY_BLOCK: &str = include_str!("fixtures/every-block.md");
const QUEUE_MOCK: &[u8] = include_bytes!("fixtures/queue-mock.png");
const PARAGRAPH: usize = 1;
const SECOND_LIST_ITEM: usize = 3;
const CODE: usize = 4;
const TABLE: usize = 5;

fn start_annotating(
    daemon: &TestDaemon,
    snapshot: &str,
    cx: &mut TestAppContext,
) -> (AnyWindowHandle, SessionId) {
    start_annotating_with_images(daemon, snapshot, &[], cx)
}

fn start_annotating_with_images(
    daemon: &TestDaemon,
    snapshot: &str,
    images: &[(&str, Vec<u8>)],
    cx: &mut TestAppContext,
) -> (AnyWindowHandle, SessionId) {
    let mut client =
        Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
            .unwrap();
    let id = client
        .create(NewSession {
            filing: annotate_filing("Release plan", "/repos/alpha"),
            snapshot: snapshot.to_owned(),
            description: None,
            attachments: images
                .iter()
                .map(|(name, _)| AttachmentDeclaration {
                    name: (*name).to_owned(),
                    kind: AttachmentKind::Image,
                })
                .collect(),
        })
        .unwrap();
    if !images.is_empty() {
        for (name, bytes) in images {
            client
                .attach(
                    id.clone(),
                    (*name).to_owned(),
                    AttachmentData::new(bytes.clone()),
                )
                .unwrap();
        }
        client.commit(id.clone()).unwrap();
    }
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window)
            .iter()
            .any(|listed| listed == "Release plan")
    });
    act(cx, window, |window, cx| {
        window.click(session_row_id(&id), cx);
    });
    wait_until(cx, window, "the doc is rendered", |window, _| {
        window.try_find(("block", 0usize)).is_some()
    });
    (window, id)
}

fn act(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    action: impl FnOnce(&mut Window, &mut App),
) {
    cx.update_window(window, |_, window, cx| action(window, cx))
        .unwrap();
}

fn click_block(cx: &mut TestAppContext, window: AnyWindowHandle, block: usize) {
    let centre = cx
        .update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let target = window.find(("block", block));
            assert!(target.visible(), "block {block} is not visible to click");
            let centre = target.bounds().center();
            window.pointer_move(centre, None, cx);
            window.pointer_down(centre, MouseButton::Left, cx);
            centre
        })
        .unwrap();
    act(cx, window, |window, cx| {
        window.pointer_up(centre, MouseButton::Left, cx)
    });
    cx.run_until_parked();
}

fn has_comment_box(window: &Window, annotation: usize) -> bool {
    let scope = ElementId::from(AnnotationId::Drafted(annotation));
    window
        .find_all("annotation-comment")
        .iter()
        .any(|comment_box| comment_box.path().contains(&scope))
}

fn comment_box_count(window: &Window) -> usize {
    window.find_all("annotation-comment").len()
}

fn open_comment_on(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    block: usize,
    annotation: usize,
) {
    click_block(cx, window, block);
    wait_until(cx, window, "the comment box is shown", |window, _| {
        has_comment_box(window, annotation)
    });
}

fn type_comment(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    annotation: usize,
    comment: &str,
) {
    act(cx, window, |window, cx| {
        window
            .within(AnnotationId::Drafted(annotation))
            .click("annotation-comment", cx);
        window.input(comment, cx);
    });
}

fn click_in_comment(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    annotation: usize,
    button: &'static str,
) {
    act(cx, window, |window, cx| {
        window
            .within(AnnotationId::Drafted(annotation))
            .click(button, cx);
    });
    cx.run_until_parked();
}

fn comment_on(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    block: usize,
    annotation: usize,
    comment: &str,
) {
    open_comment_on(cx, window, block, annotation);
    type_comment(cx, window, annotation, comment);
    click_in_comment(cx, window, annotation, "save-annotation");
}

fn comment_on_clicked(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    click: impl FnOnce(&mut Window, &mut App),
    annotation: usize,
    comment: &str,
) {
    act(cx, window, click);
    cx.run_until_parked();
    wait_until(cx, window, "the comment box is shown", |window, _| {
        has_comment_box(window, annotation)
    });
    type_comment(cx, window, annotation, comment);
    click_in_comment(cx, window, annotation, "save-annotation");
}

fn click_whole_table(table: usize) -> impl FnOnce(&mut Window, &mut App) {
    move |window, cx| {
        window
            .within(("block", table))
            .click("comment-on-whole-table", cx)
    }
}

fn click_whole_image(block: usize) -> impl FnOnce(&mut Window, &mut App) {
    move |window, cx| {
        window
            .within(("block", block))
            .click("comment-on-whole-image", cx)
    }
}

fn click_cell(table: usize, row: usize, column: usize) -> impl FnOnce(&mut Window, &mut App) {
    move |window, cx| {
        window
            .within(("block", table))
            .within(("table-row", row))
            .click(("table-cell", column), cx)
    }
}

fn request_changes(cx: &mut TestAppContext, window: AnyWindowHandle) {
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });
    wait_until(cx, window, "the session is decided", |window, _| {
        window.try_find("nothing-to-review").is_some()
    });
}

fn decision_json(daemon: &TestDaemon, id: &SessionId) -> serde_json::Value {
    let ruling: Ruling =
        Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
            .unwrap()
            .decision(id.clone())
            .unwrap()
            .expect("the session is decided")
            .ruling;
    serde_json::to_value(ruling).unwrap()
}

#[gpui_kit::test]
fn comments_added_edited_and_removed_on_blocks_reach_the_decision_as_last_left(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_annotating(&daemon, EVERY_BLOCK, cx);
    comment_on(cx, window, PARAGRAPH, 0, "say why");
    comment_on(cx, window, CODE, 1, "use the 2024 edition");
    comment_on_clicked(cx, window, click_whole_table(TABLE), 2, "who signs off?");

    click_in_comment(cx, window, 1, "edit-annotation");
    act(cx, window, |window, cx| {
        window
            .within(AnnotationId::Drafted(1))
            .input(", please", cx);
    });
    click_in_comment(cx, window, 1, "save-annotation");
    click_in_comment(cx, window, 2, "remove-annotation");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id),
        json!({
            "decision": "changes_requested",
            "annotations": [
                {
                    "file": "/repos/alpha/doc.md",
                    "lines": [3, 3],
                    "quote": "Ship the queue *before* the diff view.",
                    "comment": "say why",
                },
                {
                    "file": "/repos/alpha/doc.md",
                    "lines": [8, 10],
                    "quote": "```rust\nfn main() {}\n```",
                    "comment": "use the 2024 edition, please",
                },
            ],
        })
    );
}

#[gpui_kit::test]
fn a_comment_on_one_table_cell_and_one_on_the_whole_table_both_reach_the_decision(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_annotating(&daemon, EVERY_BLOCK, cx);
    comment_on_clicked(cx, window, click_cell(TABLE, 1, 1), 0, "Ada is away");
    comment_on_clicked(cx, window, click_whole_table(TABLE), 1, "add a when column");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id),
        json!({
            "decision": "changes_requested",
            "annotations": [
                {
                    "file": "/repos/alpha/doc.md",
                    "lines": [14, 14],
                    "columns": [10, 12],
                    "quote": "Ada",
                    "comment": "Ada is away",
                },
                {
                    "file": "/repos/alpha/doc.md",
                    "lines": [12, 14],
                    "quote": "| Step | Owner |\n| ---- | ----- |\n| Cut  | Ada   |",
                    "comment": "add a when column",
                },
            ],
        })
    );
}

#[gpui_kit::test]
fn a_table_cell_shows_as_being_commented_on_while_its_comment_is_unsaved(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);

    act(cx, window, click_cell(TABLE, 0, 1));
    wait_until(cx, window, "the comment box is shown", |window, _| {
        has_comment_box(window, 0)
    });

    act(cx, window, |window, _| {
        let commenting = window.find("commenting-cell");
        assert!(
            commenting
                .path()
                .contains(&ElementId::from(("table-cell", 1usize)))
        );
        assert_eq!(commenting_blocks(window), Vec::<usize>::new());
    });
}

fn location_of(window: &Window, annotation: usize) -> Option<String> {
    let scope = ElementId::from(AnnotationId::Drafted(annotation));
    window
        .find_all("annotation-location")
        .into_iter()
        .find(|location| location.path().contains(&scope))
        .map(|location| location.label().unwrap().to_owned())
}

#[gpui_kit::test]
fn a_comment_on_a_table_cell_says_which_cell_it_is_on_until_and_once_saved(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);

    act(cx, window, click_cell(TABLE, 1, 1));
    wait_until(cx, window, "the comment box is shown", |window, _| {
        has_comment_box(window, 0)
    });
    act(cx, window, |window, _| {
        assert_eq!(location_of(window, 0), Some("Owner · row 1".to_owned()));
    });
    type_comment(cx, window, 0, "Ada is away");
    click_in_comment(cx, window, 0, "save-annotation");
    comment_on_clicked(cx, window, click_whole_table(TABLE), 1, "add a when column");

    act(cx, window, |window, _| {
        assert_eq!(location_of(window, 0), Some("Owner · row 1".to_owned()));
        assert!(
            window
                .within(AnnotationId::Drafted(1))
                .try_find("annotation-location")
                .is_none()
        );
    });
}

const NESTED_LIST: &str = "- parent\n  - first child\n    - grandchild\n  - second child\n";

#[gpui_kit::test]
fn each_nested_list_item_takes_its_own_comment_apart_from_its_parent(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_annotating(&daemon, NESTED_LIST, cx);
    comment_on(cx, window, 0, 0, "on the parent");
    comment_on(cx, window, 2, 1, "on the grandchild");
    comment_on(cx, window, 3, 2, "on the sibling");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id),
        json!({
            "decision": "changes_requested",
            "annotations": [
                {
                    "file": "/repos/alpha/doc.md",
                    "lines": [1, 1],
                    "quote": "- parent",
                    "comment": "on the parent",
                },
                {
                    "file": "/repos/alpha/doc.md",
                    "lines": [3, 3],
                    "quote": "- grandchild",
                    "comment": "on the grandchild",
                },
                {
                    "file": "/repos/alpha/doc.md",
                    "lines": [4, 4],
                    "quote": "- second child",
                    "comment": "on the sibling",
                },
            ],
        })
    );
}

fn in_comments_column(window: &Window, annotation: usize) -> bool {
    let column = window.find("comments-column").bounds();
    let card = window.find(AnnotationId::Drafted(annotation)).bounds();
    column.left() <= card.left() && card.right() <= column.right()
}

fn comments_heading(window: &Window) -> String {
    window.find("comments-column").label().unwrap().to_owned()
}

fn comments_hidden(window: &Window) -> bool {
    window.try_find("show-comments").is_some()
}

fn toggle_comments(cx: &mut TestAppContext, window: AnyWindowHandle, toggle: &'static str) {
    act(cx, window, |window, cx| window.click(toggle, cx));
    wait_until(cx, window, "the comments column is toggled", |window, _| {
        comments_hidden(window) == (toggle == "hide-comments")
    });
}

fn collapsed_count(window: &Window) -> Option<String> {
    window
        .try_find("comments-count")
        .and_then(|count| count.label().map(str::to_owned))
}

#[gpui_kit::test]
fn a_doc_without_comments_opens_with_the_comments_column_collapsed(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);
    act(cx, window, |window, _| {
        assert!(comments_hidden(window));
        assert!(window.try_find("comments-count").is_none());
    });

    toggle_comments(cx, window, "show-comments");

    act(cx, window, |window, _| {
        assert_eq!(comments_heading(window), "Comments · 0");
        assert_eq!(
            window.find("no-comments").label(),
            Some("Click a block to comment")
        );
    });
}

#[gpui_kit::test]
fn commenting_on_a_block_opens_the_collapsed_comments_column(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);

    open_comment_on(cx, window, SECOND_LIST_ITEM, 0);

    act(cx, window, |window, _| {
        assert!(!comments_hidden(window));
        assert!(in_comments_column(window, 0));
        assert_eq!(comments_heading(window), "Comments · 1");
        assert!(window.try_find("no-comments").is_none());
    });
}

#[gpui_kit::test]
fn the_collapsed_column_counts_its_comments_and_stays_open_once_the_last_is_removed(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);
    comment_on(cx, window, PARAGRAPH, 0, "say why");
    comment_on(cx, window, CODE, 1, "pin it");

    toggle_comments(cx, window, "hide-comments");
    act(cx, window, |window, _| {
        assert_eq!(collapsed_count(window).as_deref(), Some("2"))
    });
    toggle_comments(cx, window, "show-comments");
    click_in_comment(cx, window, 0, "remove-annotation");
    click_in_comment(cx, window, 1, "remove-annotation");

    wait_until(cx, window, "the column is open and empty", |window, _| {
        !comments_hidden(window) && window.try_find("no-comments").is_some()
    });
}

#[gpui_kit::test]
fn the_comment_icon_opens_the_collapsed_column_and_locates_the_comments(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);
    comment_on(cx, window, CODE, 0, "pin it");
    toggle_comments(cx, window, "hide-comments");

    act(cx, window, |window, cx| {
        window.within(("block", CODE)).click("locate-comments", cx)
    });

    wait_until(
        cx,
        window,
        "the column is open with the comment located",
        |window, _| !comments_hidden(window) && located_comments(window) == ["annotation-0"],
    );
}

#[gpui_kit::test]
fn the_comment_icon_of_a_located_block_reopens_the_column_still_locating_it(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);
    comment_on(cx, window, CODE, 0, "pin it");
    let click_icon = |cx: &mut TestAppContext| {
        act(cx, window, |window, cx| {
            window.within(("block", CODE)).click("locate-comments", cx)
        });
    };
    click_icon(cx);
    wait_until(cx, window, "the comment is located", |window, _| {
        located_comments(window) == ["annotation-0"]
    });
    toggle_comments(cx, window, "hide-comments");

    click_icon(cx);

    wait_until(
        cx,
        window,
        "the column is open with the comment still located",
        |window, _| !comments_hidden(window) && located_comments(window) == ["annotation-0"],
    );
}

#[gpui_kit::test]
fn choosing_a_verdict_with_an_unsaved_comment_opens_the_collapsed_column(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);
    open_comment_on(cx, window, PARAGRAPH, 0);
    type_comment(cx, window, 0, "too long");
    toggle_comments(cx, window, "hide-comments");

    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });

    wait_until(cx, window, "the unsaved comment is shown", |window, _| {
        !comments_hidden(window) && comment_in_view(window, 0)
    });
}

#[gpui_kit::test]
fn the_reading_column_is_centred_in_the_doc_pane_with_the_contents_open_or_hidden(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);
    comment_on(cx, window, PARAGRAPH, 0, "say why");
    let assert_centred = |window: &Window| {
        let pane = window.find("markdown-doc").bounds();
        let heading = window.find(("block", 0usize)).bounds();
        assert!((pane.center().x - heading.center().x).abs() < px(1.));
    };
    act(cx, window, |window, _| assert_centred(window));

    act(cx, window, |window, cx| {
        window.click("hide-table-of-contents", cx)
    });
    wait_until(cx, window, "the contents are hidden", |window, _| {
        window.try_find("show-table-of-contents").is_some()
    });

    act(cx, window, |window, _| assert_centred(window));
}

#[gpui_kit::test]
fn comments_are_listed_in_the_order_of_their_blocks_whatever_order_they_were_left_in(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);
    let block_tops = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, _| {
            (0..7usize)
                .map(|block| window.find(("block", block)).bounds().top())
                .collect::<Vec<_>>()
        })
        .unwrap()
    };
    let uncommented = block_tops(cx);

    comment_on(cx, window, CODE, 0, "pin it");
    comment_on(cx, window, PARAGRAPH, 1, "say why");
    comment_on(cx, window, CODE, 2, "and the edition");

    act(cx, window, |window, _| {
        let top_of = |annotation: usize| {
            window
                .find(AnnotationId::Drafted(annotation))
                .bounds()
                .top()
        };
        assert!(top_of(1) < top_of(0));
        assert!(top_of(0) < top_of(2));
        assert_eq!(comments_heading(window), "Comments · 3");
    });
    assert_eq!(block_tops(cx), uncommented);
}

fn located_comments(window: &Window) -> Vec<String> {
    window
        .find_all_by_label("Located")
        .iter()
        .filter_map(|located| match located.path().last() {
            Some(ElementId::NamedChild(card, _)) => Some(card.to_string()),
            _ => None,
        })
        .collect()
}

#[gpui_kit::test]
fn the_comment_icon_beside_a_block_locates_its_comments_until_clicked_again(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);
    comment_on(cx, window, PARAGRAPH, 0, "say why");
    comment_on(cx, window, CODE, 1, "pin it");
    comment_on(cx, window, CODE, 2, "and the edition");
    let click_icon_of = |cx: &mut TestAppContext, block: usize| {
        act(cx, window, |window, cx| {
            window.within(("block", block)).click("locate-comments", cx)
        });
    };

    click_icon_of(cx, CODE);
    wait_until(
        cx,
        window,
        "the code block's comments are located",
        |window, _| located_comments(window) == ["annotation-1", "annotation-2"],
    );
    click_icon_of(cx, PARAGRAPH);
    wait_until(
        cx,
        window,
        "the paragraph's comments are located instead",
        |window, _| located_comments(window) == ["annotation-0"],
    );
    click_icon_of(cx, PARAGRAPH);
    wait_until(cx, window, "no comments are located", |window, _| {
        located_comments(window).is_empty()
    });
    act(cx, window, |window, _| {
        assert_eq!(comment_box_count(window), 0)
    });
}

#[gpui_kit::test]
fn the_comment_icon_scrolls_the_comments_column_to_the_block_s_first_comment(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let long_doc: String = (1..=20).map(|n| format!("Paragraph {n}.\n\n")).collect();
    let (window, _) = start_annotating(&daemon, &long_doc, cx);
    for block in 0..12 {
        comment_on(cx, window, block, block, "saved");
    }
    scroll_comments(cx, window, -10_000.);
    wait_until(
        cx,
        window,
        "the first comment is scrolled away",
        |window, _| !comment_in_view(window, 0),
    );

    act(cx, window, |window, cx| {
        window
            .within(("block", 0usize))
            .click("locate-comments", cx)
    });

    wait_until(
        cx,
        window,
        "the first comment is scrolled back into view",
        |window, _| comment_in_view(window, 0),
    );
}

#[gpui_kit::test]
fn commenting_on_a_block_scrolls_the_comments_column_to_the_new_comment(cx: &mut TestAppContext) {
    const NEW: usize = 12;
    let daemon = TestDaemon::start();
    let long_doc: String = (1..=20).map(|n| format!("Paragraph {n}.\n\n")).collect();
    let (window, _) = start_annotating(&daemon, &long_doc, cx);
    for annotation in 0..NEW {
        comment_on(cx, window, annotation + 1, annotation, "saved");
    }
    scroll_comments(cx, window, -10_000.);
    wait_until(
        cx,
        window,
        "the first comment is scrolled away",
        |window, _| !comment_in_view(window, 0),
    );

    open_comment_on(cx, window, 0, NEW);

    wait_until(
        cx,
        window,
        "the new comment is scrolled into view",
        |window, _| comment_in_view(window, NEW),
    );
}

fn excerpt_of(window: &Window, annotation: usize) -> String {
    window
        .find_all("comment-excerpt")
        .into_iter()
        .find(|excerpt| {
            excerpt
                .path()
                .contains(&AnnotationId::Drafted(annotation).listed())
        })
        .and_then(|excerpt| excerpt.label().map(str::to_owned))
        .unwrap_or_default()
}

#[gpui_kit::test]
fn each_comment_shows_an_excerpt_of_what_it_is_on_as_rendered(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);

    comment_on(cx, window, SECOND_LIST_ITEM, 0, "who decides?");
    comment_on(cx, window, CODE, 1, "pin it");
    comment_on_clicked(cx, window, click_cell(TABLE, 1, 1), 2, "away");
    comment_on_clicked(cx, window, click_whole_table(TABLE), 3, "reorder");

    act(cx, window, |window, _| {
        assert_eq!(
            (0..4)
                .map(|annotation| excerpt_of(window, annotation))
                .collect::<Vec<_>>(),
            ["Decide them", "fn main() {}", "Ada", "Step · Owner"]
        )
    });
}

#[gpui_kit::test]
fn clicking_an_excerpt_scrolls_the_doc_to_its_block_and_points_it_out_for_a_moment(
    cx: &mut TestAppContext,
) {
    const DEEP_BLOCK: usize = 45;
    let daemon = TestDaemon::start();
    let long_doc: String = (1..=60).map(|n| format!("Paragraph {n}.\n\n")).collect();
    let (window, _) = start_annotating(&daemon, &long_doc, cx);
    let deep_block_in_view = |window: &Window| {
        let doc = window.find("markdown-doc").bounds();
        window.try_find(("block", DEEP_BLOCK)).is_some_and(|block| {
            let shown = block.bounds();
            doc.top() <= shown.top() && shown.bottom() <= doc.bottom()
        })
    };
    wait_until(cx, window, "the deep block is scrolled to", |window, cx| {
        let in_view = deep_block_in_view(window);
        if !in_view {
            window.scroll(
                "markdown-doc",
                ScrollDelta::Pixels(point(px(0.), px(-200.))),
                cx,
            );
        }
        in_view
    });
    comment_on(cx, window, DEEP_BLOCK, 0, "say more");
    act(cx, window, |window, cx| {
        window.scroll(
            "markdown-doc",
            ScrollDelta::Pixels(point(px(0.), px(10_000.))),
            cx,
        )
    });
    wait_until(cx, window, "the block is scrolled away", |window, _| {
        !deep_block_in_view(window)
    });

    let click_excerpt = |cx: &mut TestAppContext| {
        act(cx, window, |window, cx| {
            window
                .within(AnnotationId::Drafted(0).listed())
                .click("comment-excerpt", cx)
        })
    };
    let pointed_out = |window: &mut Window| {
        window
            .within(("block", DEEP_BLOCK))
            .try_find("pointed-out-block")
            .is_some()
    };

    click_excerpt(cx);

    wait_until(
        cx,
        window,
        "the block is in view and pointed out",
        |window, _| deep_block_in_view(window) && pointed_out(window),
    );
    cx.executor().advance_clock(Duration::from_secs(1));
    click_excerpt(cx);
    cx.executor().advance_clock(Duration::from_secs(1));
    wait_until(
        cx,
        window,
        "a second click keeps it pointed out past the first click's moment",
        |window, _| pointed_out(window),
    );
    cx.executor().advance_clock(Duration::from_secs(1));
    wait_until(
        cx,
        window,
        "the block stops being pointed out",
        |window, _| window.try_find("pointed-out-block").is_none(),
    );
}

#[gpui_kit::test]
fn clicking_the_excerpt_of_a_block_taller_than_the_doc_scrolls_to_its_start(
    cx: &mut TestAppContext,
) {
    const TALL_BLOCK: usize = 30;
    let daemon = TestDaemon::start();
    let filler: String = (0..TALL_BLOCK)
        .map(|n| format!("Paragraph {n}.\n\n"))
        .collect();
    let code: String = (1..=60).map(|n| format!("line {n}\n")).collect();
    let doc = format!("{filler}```\n{code}```\n\nThe end.\n");
    let (window, _) = start_annotating(&daemon, &doc, cx);
    let tall_block_top_below_doc_top = |window: &Window| {
        let doc = window.find("markdown-doc").bounds();
        window
            .try_find(("block", TALL_BLOCK))
            .map(|block| block.bounds().top() - doc.top())
    };
    wait_until(
        cx,
        window,
        "the tall block starts near the doc's top",
        |window, cx| {
            let near_top = tall_block_top_below_doc_top(window)
                .is_some_and(|below| px(0.) <= below && below <= px(100.));
            if !near_top {
                window.scroll(
                    "markdown-doc",
                    ScrollDelta::Pixels(point(px(0.), px(-40.))),
                    cx,
                );
            }
            near_top
        },
    );
    comment_on(cx, window, TALL_BLOCK, 0, "split this");
    act(cx, window, |window, cx| {
        window.scroll(
            "markdown-doc",
            ScrollDelta::Pixels(point(px(0.), px(10_000.))),
            cx,
        )
    });
    wait_until(
        cx,
        window,
        "the tall block is scrolled away",
        |window, _| tall_block_top_below_doc_top(window).is_none(),
    );

    act(cx, window, |window, cx| {
        window
            .within(AnnotationId::Drafted(0).listed())
            .click("comment-excerpt", cx)
    });

    wait_until(
        cx,
        window,
        "the tall block starts at the doc's top",
        |window, _| tall_block_top_below_doc_top(window).is_some_and(|below| below.abs() < px(1.)),
    );
}

fn comment_in_view(window: &Window, annotation: usize) -> bool {
    let list = window.find("comments-list").bounds();
    let shown = window.find(AnnotationId::Drafted(annotation)).bounds();
    list.top() <= shown.top() && shown.bottom() <= list.bottom()
}

fn scroll_comments(cx: &mut TestAppContext, window: AnyWindowHandle, by: f32) {
    act(cx, window, |window, cx| {
        window.scroll(
            "comments-list",
            ScrollDelta::Pixels(point(px(0.), px(by))),
            cx,
        );
    });
}

fn comments_column_width(cx: &mut TestAppContext, window: AnyWindowHandle) -> Pixels {
    cx.update_window(window, |_, window, _| {
        window.find("comments-column").bounds().size.width
    })
    .unwrap()
}

fn drag_comments_edge_to(cx: &mut TestAppContext, window: AnyWindowHandle, width: Pixels) {
    act(cx, window, |window, cx| {
        let column = window.find("comments-column").bounds();
        let y = column.center().y;
        window.drag(
            point(column.left() + px(2.), y),
            point(column.right() - width, y),
            cx,
        );
    });
}

#[gpui_kit::test]
fn dragging_the_comments_column_edge_resizes_it_within_its_bounds(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);
    toggle_comments(cx, window, "show-comments");
    assert_eq!(comments_column_width(cx, window), px(320.));

    drag_comments_edge_to(cx, window, px(400.));
    wait_until(cx, window, "the column is wider", |window, _| {
        window.find("comments-column").bounds().size.width == px(400.)
    });
    drag_comments_edge_to(cx, window, px(1000.));
    wait_until(cx, window, "the column is at its widest", |window, _| {
        window.find("comments-column").bounds().size.width == px(480.)
    });
    drag_comments_edge_to(cx, window, px(50.));
    wait_until(cx, window, "the column is at its narrowest", |window, _| {
        window.find("comments-column").bounds().size.width == px(240.)
    });
}

fn commented_blocks(window: &Window) -> Vec<usize> {
    (0..7)
        .filter(|block| {
            window.find_all("commented-block").iter().any(|commented| {
                commented
                    .path()
                    .contains(&ElementId::from(("block", *block)))
            })
        })
        .collect()
}

#[gpui_kit::test]
fn a_block_is_marked_as_commented_while_it_carries_a_comment(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);

    comment_on(cx, window, PARAGRAPH, 0, "say why");
    open_comment_on(cx, window, CODE, 1);
    act(cx, window, |window, _| {
        assert_eq!(commented_blocks(window), [PARAGRAPH, CODE])
    });

    click_in_comment(cx, window, 0, "remove-annotation");
    wait_until(
        cx,
        window,
        "only the block with a comment is marked",
        |window, _| commented_blocks(window) == [CODE],
    );
}

fn commenting_blocks(window: &Window) -> Vec<usize> {
    (0..7)
        .filter(|block| {
            window
                .find_all("commenting-block")
                .iter()
                .any(|commenting| {
                    commenting
                        .path()
                        .contains(&ElementId::from(("block", *block)))
                })
        })
        .collect()
}

#[gpui_kit::test]
fn a_block_shows_as_being_commented_on_while_its_comment_is_unsaved(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);
    comment_on(cx, window, PARAGRAPH, 0, "say why");

    open_comment_on(cx, window, CODE, 1);
    act(cx, window, |window, _| {
        assert_eq!(commenting_blocks(window), [CODE])
    });

    type_comment(cx, window, 1, "pin it");
    click_in_comment(cx, window, 1, "save-annotation");
    wait_until(
        cx,
        window,
        "no block shows as being commented on",
        |window, _| commenting_blocks(window).is_empty(),
    );
}

#[gpui_kit::test]
fn a_blank_comment_box_moves_to_the_next_block_clicked(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_annotating(&daemon, EVERY_BLOCK, cx);
    open_comment_on(cx, window, PARAGRAPH, 0);

    click_block(cx, window, CODE);
    act(cx, window, |window, _| {
        assert_eq!(comment_box_count(window), 1)
    });
    type_comment(cx, window, 0, "why rust?");
    click_in_comment(cx, window, 0, "save-annotation");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "file": "/repos/alpha/doc.md",
            "lines": [8, 10],
            "quote": "```rust\nfn main() {}\n```",
            "comment": "why rust?",
        }])
    );
}

#[gpui_kit::test]
fn cmd_enter_in_a_block_comment_saves_it(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_annotating(&daemon, EVERY_BLOCK, cx);
    open_comment_on(cx, window, PARAGRAPH, 0);
    type_comment(cx, window, 0, "tighten this");

    act(cx, window, |window, cx| window.press("cmd-enter", cx));
    wait_until(cx, window, "the comment is saved", |window, _| {
        !has_comment_box(window, 0)
    });
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0]["comment"],
        json!("tighten this")
    );
}

#[gpui_kit::test]
fn escape_in_a_new_blank_block_comment_discards_it(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_annotating(&daemon, EVERY_BLOCK, cx);
    open_comment_on(cx, window, PARAGRAPH, 0);
    type_comment(cx, window, 0, "");

    act(cx, window, |window, cx| window.press("escape", cx));
    wait_until(cx, window, "the comment is gone", |window, _| {
        !has_comment_box(window, 0)
    });
    request_changes(cx, window);

    assert_eq!(decision_json(&daemon, &id)["annotations"], json!([]));
}

#[gpui_kit::test]
fn escape_in_a_block_comment_with_text_leaves_it_unsaved_and_takes_no_more_typing(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_annotating(&daemon, EVERY_BLOCK, cx);
    open_comment_on(cx, window, PARAGRAPH, 0);
    type_comment(cx, window, 0, "tighten this");

    act(cx, window, |window, cx| {
        window.press("escape", cx);
        window.input(" up", cx);
    });
    act(cx, window, |window, _| {
        assert!(has_comment_box(window, 0));
        assert!(window.try_find("unsaved-comment").is_some());
    });
    click_in_comment(cx, window, 0, "save-annotation");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0]["comment"],
        json!("tighten this")
    );
}

#[gpui_kit::test]
fn a_horizontal_rule_takes_no_comment(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, "Before.\n\n---\n\nAfter.\n", cx);

    click_block(cx, window, 1);

    act(cx, window, |window, _| {
        assert_eq!(comment_box_count(window), 0)
    });
}

#[gpui_kit::test]
fn choosing_a_verdict_with_an_unsaved_block_comment_scrolls_back_to_it(cx: &mut TestAppContext) {
    const SAVED: usize = 12;
    let daemon = TestDaemon::start();
    let long_doc: String = (1..=20).map(|n| format!("Paragraph {n}.\n\n")).collect();
    let (window, id) = start_annotating(&daemon, &long_doc, cx);
    open_comment_on(cx, window, 0, 0);
    type_comment(cx, window, 0, "too long");
    for block in 1..=SAVED {
        comment_on(cx, window, block, block, "saved");
    }
    scroll_comments(cx, window, -10_000.);
    wait_until(cx, window, "the comment is scrolled away", |window, _| {
        !comment_in_view(window, 0)
    });

    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });

    wait_until(
        cx,
        window,
        "the comment is scrolled back into view",
        |window, _| comment_in_view(window, 0),
    );
    act(cx, window, |window, cx| window.input(", cut it", cx));
    click_in_comment(cx, window, 0, "save-annotation");
    request_changes(cx, window);
    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0]["comment"],
        json!("too long, cut it")
    );
}

#[gpui_kit::test]
fn following_a_link_in_a_block_opens_no_comment(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, "[the spec](https://example.com/spec)\n", cx);

    act(cx, window, |window, cx| {
        let block = window.find(("block", 0usize)).bounds();
        window.click_at(
            ("block", 0usize),
            point(px(10.), block.size.height / 2.),
            cx,
        );
    });
    cx.run_until_parked();

    act(cx, window, |window, _| {
        assert_eq!(comment_box_count(window), 0)
    });
}

#[gpui_kit::test]
fn a_block_drawn_as_an_image_and_the_blocks_around_an_undecodable_one_take_comments(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let doc = "![the queue](queue.png)\n\n![broken](broken.png)\n\nShip it.\n";
    let (window, id) = start_annotating_with_images(
        &daemon,
        doc,
        &[
            ("queue.png", QUEUE_MOCK.to_vec()),
            ("broken.png", png_header(40, 30)),
        ],
        cx,
    );
    wait_until(
        cx,
        window,
        "one image is drawn and one is unavailable",
        |window, _| {
            window.find_all("image-loading").is_empty()
                && window.find_all("image-decoding").is_empty()
                && !window.find_all("image-shown").is_empty()
                && !window.find_all("image-unavailable").is_empty()
        },
    );

    comment_on_clicked(cx, window, click_whole_image(0), 0, "crop the sidebar");
    comment_on(cx, window, 2, 1, "when?");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id),
        json!({
            "decision": "changes_requested",
            "annotations": [
                {
                    "file": "/repos/alpha/doc.md",
                    "lines": [1, 1],
                    "quote": "![the queue](queue.png)",
                    "comment": "crop the sidebar",
                },
                {
                    "file": "/repos/alpha/doc.md",
                    "lines": [5, 5],
                    "quote": "Ship it.",
                    "comment": "when?",
                },
            ],
        })
    );
}

#[gpui_kit::test]
fn a_click_on_a_block_takes_typing_into_its_new_comment_box(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_annotating(&daemon, EVERY_BLOCK, cx);

    click_block(cx, window, PARAGRAPH);
    act(cx, window, |window, cx| {
        window
            .within(AnnotationId::Drafted(0))
            .input("typed straight away", cx);
    });
    click_in_comment(cx, window, 0, "save-annotation");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0]["comment"],
        json!("typed straight away")
    );
}
