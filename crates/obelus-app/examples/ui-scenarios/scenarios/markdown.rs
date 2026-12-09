use std::sync::Arc;

use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{App, ElementId, Window, point, px};
use obelus_app::test_support::listed_titles;
use obelus_protocol::NewSession;
use obelus_protocol::test_support::annotate_filing;

use crate::harness::Harness;
use crate::scenarios::Scenario;

const EVERY_BLOCK: &str = include_str!("../../../tests/fixtures/every-block.md");
const PARAGRAPH: usize = 1;
const FIRST_LIST_ITEM: usize = 2;
const CODE: usize = 4;
const SECTIONED_PLAN: &str = "# Release plan\n\nShip the queue *before* the diff view, so agents can file work from day one.\n\n## Scope\n\nThe first release covers filing and deciding sessions.\n\n- File sessions\n- Decide them\n\n### Out of scope\n\nNotifications wait for the second release.\n\n## Rollout\n\nCut the release on a Tuesday.\n\n```rust\nfn main() {}\n```\n\n## Risks\n\n> Nothing ships on a Friday.\n";
const SCOPE_PARAGRAPH: usize = 3;
const ROLLOUT_STEPS: &str = "# Rollout\n\n- Cut the release\n  - Tag the commit\n  - Build the bundle\n- Announce it\n\n| Step | Owner | When |\n| ---- | :---: | ---: |\n| Cut  | Ada   | Tue  |\n| Ship | Grace | Wed  |\n| Tell |\n";
const PARENT_LIST_ITEM: usize = 1;
const NESTED_LIST_ITEM: usize = 2;
const STEPS_TABLE: usize = 5;
const ROLLOUT_PARAGRAPH: usize = 9;

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "doc-block-hovered",
        run: doc_block_hovered,
    },
    Scenario {
        name: "doc-block-comments",
        run: doc_block_comments,
    },
    Scenario {
        name: "doc-multi-line-comment-saved",
        run: doc_multi_line_comment_saved,
    },
    Scenario {
        name: "doc-sections-commented-with-the-sidebar-hidden",
        run: doc_sections_commented_with_the_sidebar_hidden,
    },
    Scenario {
        name: "doc-comments-on-adjacent-blocks",
        run: doc_comments_on_adjacent_blocks,
    },
    Scenario {
        name: "doc-comments-located-from-their-block",
        run: doc_comments_located_from_their_block,
    },
    Scenario {
        name: "doc-parent-list-item-commented",
        run: doc_parent_list_item_commented,
    },
    Scenario {
        name: "doc-nested-list-item-commented",
        run: doc_nested_list_item_commented,
    },
    Scenario {
        name: "doc-table-commented",
        run: doc_table_commented,
    },
    Scenario {
        name: "doc-table-cell-commented",
        run: doc_table_cell_commented,
    },
    Scenario {
        name: "doc-table-cell-and-whole-table-commented",
        run: doc_table_cell_and_whole_table_commented,
    },
    Scenario {
        name: "doc-contents-hidden",
        run: doc_contents_hidden,
    },
    Scenario {
        name: "doc-commented-with-the-contents-hidden",
        run: doc_commented_with_the_contents_hidden,
    },
    Scenario {
        name: "doc-comments-column-at-its-widest",
        run: doc_comments_column_at_its_widest,
    },
    Scenario {
        name: "doc-comments-collapsed",
        run: doc_comments_collapsed,
    },
    Scenario {
        name: "doc-excerpt-clicked",
        run: doc_excerpt_clicked,
    },
];

fn open_doc(harness: &mut Harness) -> anyhow::Result<()> {
    open(harness, EVERY_BLOCK)
}

fn open(harness: &mut Harness, doc: &str) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: annotate_filing("Draft the release plan", "/repos/alpha"),
        snapshot: doc.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.wait_until("the session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })?;
    harness.wait_until("the doc is shown", |window, _| {
        window.try_find(("block", 0usize)).is_some()
    })
}

fn doc_block_hovered(harness: &mut Harness) -> anyhow::Result<()> {
    open_doc(harness)?;
    harness.update_window(|window, cx| window.hover(("block", PARAGRAPH), cx))?;
    harness.wait_until("a frame is rendered with the block hovered", |_, _| true)
}

fn doc_block_comments(harness: &mut Harness) -> anyhow::Result<()> {
    open_doc(harness)?;
    comment_on(harness, PARAGRAPH, 0, "Say why the queue comes first.")?;
    save(harness, 0)?;
    comment_on(harness, CODE, 1, "Pin the edition.")
}

fn doc_multi_line_comment_saved(harness: &mut Harness) -> anyhow::Result<()> {
    open_doc(harness)?;
    comment_on(
        harness,
        PARAGRAPH,
        0,
        "Say why the queue comes first: agents need somewhere to file work before there is anything to review it with.\nLink the spec too.",
    )?;
    save(harness, 0)
}

fn open_rollout_steps(harness: &mut Harness) -> anyhow::Result<()> {
    open(harness, ROLLOUT_STEPS)?;
    harness.update_window(|window, cx| window.click("sidebar-toggle", cx))
}

fn doc_parent_list_item_commented(harness: &mut Harness) -> anyhow::Result<()> {
    open_rollout_steps(harness)?;
    comment_on(harness, PARENT_LIST_ITEM, 0, "Who cuts it?")
}

fn doc_nested_list_item_commented(harness: &mut Harness) -> anyhow::Result<()> {
    open_rollout_steps(harness)?;
    comment_on(harness, PARENT_LIST_ITEM, 0, "Who cuts it?")?;
    save(harness, 0)?;
    comment_on(harness, NESTED_LIST_ITEM, 1, "Sign the tag.")
}

fn doc_table_commented(harness: &mut Harness) -> anyhow::Result<()> {
    open_rollout_steps(harness)?;
    comment_on_clicked(
        harness,
        |window, cx| {
            window
                .within(("block", STEPS_TABLE))
                .click("comment-on-whole-table", cx)
        },
        0,
        "Add a rollback row.",
    )
}

fn doc_table_cell_commented(harness: &mut Harness) -> anyhow::Result<()> {
    open_rollout_steps(harness)?;
    comment_on_clicked(
        harness,
        |window, cx| {
            window
                .within(("block", STEPS_TABLE))
                .within(("table-row", 2usize))
                .click(("table-cell", 1usize), cx)
        },
        0,
        "Grace is out that week.",
    )
}

fn doc_table_cell_and_whole_table_commented(harness: &mut Harness) -> anyhow::Result<()> {
    doc_table_cell_commented(harness)?;
    save(harness, 0)?;
    comment_on_clicked(
        harness,
        |window, cx| {
            window
                .within(("block", STEPS_TABLE))
                .click("comment-on-whole-table", cx)
        },
        1,
        "Add a rollback row.",
    )
}

fn doc_sections_commented_with_the_sidebar_hidden(harness: &mut Harness) -> anyhow::Result<()> {
    open(harness, SECTIONED_PLAN)?;
    harness.update_window(|window, cx| window.click("sidebar-toggle", cx))?;
    comment_on(harness, SCOPE_PARAGRAPH, 0, "Say which agents file first.")?;
    save(harness, 0)?;
    comment_on(harness, ROLLOUT_PARAGRAPH, 1, "Which Tuesday?")
}

fn doc_comments_on_adjacent_blocks(harness: &mut Harness) -> anyhow::Result<()> {
    open_doc(harness)?;
    comment_on(
        harness,
        FIRST_LIST_ITEM,
        0,
        "Filing needs the socket protocol settled first, so call that out as a dependency.",
    )?;
    save(harness, 0)?;
    comment_on(harness, FIRST_LIST_ITEM + 1, 1, "And who decides?")
}

fn doc_comments_located_from_their_block(harness: &mut Harness) -> anyhow::Result<()> {
    open_doc(harness)?;
    comment_on(
        harness,
        FIRST_LIST_ITEM,
        0,
        "Filing needs the socket protocol settled first, so call that out as a dependency.",
    )?;
    save(harness, 0)?;
    comment_on(harness, FIRST_LIST_ITEM + 1, 1, "And who decides?")?;
    save(harness, 1)?;
    harness.update_window(|window, cx| {
        window
            .within(("block", FIRST_LIST_ITEM + 1))
            .click("locate-comments", cx);
    })?;
    harness.wait_until("the second item's comments are located", |window, _| {
        window.try_find_by_label("Located").is_some()
    })
}

fn doc_contents_hidden(harness: &mut Harness) -> anyhow::Result<()> {
    open_doc(harness)?;
    harness.update_window(|window, cx| window.click("hide-table-of-contents", cx))?;
    harness.wait_until("the contents are hidden", |window, _| {
        window.try_find("show-table-of-contents").is_some()
    })
}

fn doc_commented_with_the_contents_hidden(harness: &mut Harness) -> anyhow::Result<()> {
    open_doc(harness)?;
    comment_on(harness, PARAGRAPH, 0, "Say why the queue comes first.")?;
    save(harness, 0)?;
    harness.update_window(|window, cx| window.click("hide-table-of-contents", cx))?;
    harness.wait_until("the contents are hidden", |window, _| {
        window.try_find("show-table-of-contents").is_some()
    })
}

fn doc_comments_column_at_its_widest(harness: &mut Harness) -> anyhow::Result<()> {
    open_doc(harness)?;
    comment_on(
        harness,
        FIRST_LIST_ITEM,
        0,
        "Filing needs the socket protocol settled first, so call that out as a dependency.",
    )?;
    save(harness, 0)?;
    harness.update_window(|window, cx| {
        let column = window.find("comments-column").bounds();
        let y = column.center().y;
        window.drag(
            point(column.left() + px(2.), y),
            point(column.right() - px(1000.), y),
            cx,
        );
    })?;
    harness.wait_until("the comments column is at its widest", |window, _| {
        window.find("comments-column").bounds().size.width == px(480.)
    })
}

fn doc_comments_collapsed(harness: &mut Harness) -> anyhow::Result<()> {
    open_doc(harness)?;
    comment_on(harness, PARAGRAPH, 0, "Say why the queue comes first.")?;
    save(harness, 0)?;
    comment_on(harness, CODE, 1, "Pin the edition.")?;
    save(harness, 1)?;
    harness.update_window(|window, cx| window.click("hide-comments", cx))?;
    harness.wait_until("the comments are collapsed to a strip", |window, _| {
        window.try_find("comments-count").is_some()
    })
}

fn doc_excerpt_clicked(harness: &mut Harness) -> anyhow::Result<()> {
    open_doc(harness)?;
    comment_on(harness, CODE, 0, "Pin the edition.")?;
    save(harness, 0)?;
    harness.update_window(|window, cx| {
        window
            .within(ElementId::NamedChild(
                Arc::new(ElementId::from(("annotation", 0usize))),
                "listed".into(),
            ))
            .click("comment-excerpt", cx);
    })?;
    harness.wait_until("the code block is pointed out", |window, _| {
        window.try_find("pointed-out-block").is_some()
    })
}

fn save(harness: &mut Harness, annotation: usize) -> anyhow::Result<()> {
    let saved = ElementId::from(("annotation", annotation));
    harness.update_window(|window, cx| {
        window.within(saved.clone()).click("save-annotation", cx);
    })?;
    harness.wait_until("the comment is saved", |window, _| {
        window
            .find_all("saved-comment")
            .iter()
            .any(|comment| comment.path().contains(&saved))
    })
}

fn comment_on(
    harness: &mut Harness,
    block: usize,
    annotation: usize,
    comment: &str,
) -> anyhow::Result<()> {
    comment_on_clicked(
        harness,
        |window, cx| window.click(("block", block), cx),
        annotation,
        comment,
    )
}

fn comment_on_clicked(
    harness: &mut Harness,
    click: impl FnOnce(&mut Window, &mut App),
    annotation: usize,
    comment: &str,
) -> anyhow::Result<()> {
    let scope = ElementId::from(("annotation", annotation));
    harness.update_window(click)?;
    harness.wait_until("the comment box is shown", |window, _| {
        window
            .within(scope.clone())
            .try_find("annotation-comment")
            .is_some()
    })?;
    harness.update_window(|window, cx| {
        window.within(scope.clone()).click("annotation-comment", cx);
        window.input(comment, cx);
    })?;
    harness.wait_until("a frame is rendered after typing the comment", |_, _| true)
}
