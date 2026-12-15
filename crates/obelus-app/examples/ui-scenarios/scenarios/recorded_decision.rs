use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{ElementId, Role};
use obelus_app::test_support::{AnnotationId, listed_titles};
use obelus_protocol::test_support::{annotate_filing, file_lines, review_filing};
use obelus_protocol::{
    Anchor, Annotation, DiffLines, FileSpan, ImageRegion, NewSession, PixelRegion, Ruling,
    SessionId, Verdict,
};

use crate::harness::Harness;
use crate::scenarios::Scenario;
use crate::scenarios::drawn_image::{DOC_WITH_A_SCREENSHOT, QUEUE_MOCK, wait_for_shown_images};

const SOCKET_PATCH: &str = include_str!("../../../tests/fixtures/socket.patch");
const WIDE_CONTEXT_PATCH: &str = include_str!("../../../tests/fixtures/wide-context.patch");
const RELEASE_PLAN: &str = "# Release plan\n\nShip the queue *before* the diff view.\n\n- File sessions\n- Decide them\n\n> Nothing ships on a Friday.\n";

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "decided-review-session",
        run: decided_review_session,
    },
    Scenario {
        name: "decided-review-session-with-unshown-comments",
        run: decided_review_session_with_unshown_comments,
    },
    Scenario {
        name: "decided-review-session-with-comment-on-folded-context",
        run: decided_review_session_with_comment_on_folded_context,
    },
    Scenario {
        name: "decided-review-session-taller-than-the-window",
        run: decided_review_session_taller_than_the_window,
    },
    Scenario {
        name: "decided-annotate-session",
        run: decided_annotate_session,
    },
    Scenario {
        name: "decided-annotate-session-with-image-regions",
        run: decided_annotate_session_with_image_regions,
    },
    Scenario {
        name: "decided-lightbox-hovering-an-image-region",
        run: decided_lightbox_hovering_an_image_region,
    },
];

fn decided_review_session(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing("Tighten socket error handling", "/repos/beta"),
        snapshot: SOCKET_PATCH.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: Some("Close. Log the socket path when the bind fails.".to_owned()),
            annotations: vec![
                annotation(on_old("src/socket.rs", 4, 5), "Keep the panic message."),
                annotation(
                    Anchor::Diff(DiffLines::OldAndNew {
                        old: file_lines("src/socket.rs", 4, 5),
                        new: file_lines("src/socket.rs", 4, 7),
                    }),
                    "Return the error rather than logging it here.",
                ),
            ],
        },
    )?;
    open_from_done(harness, &id)?;
    harness.wait_until("the diff is shown with its decision", |window, _| {
        window.try_find("recorded-decision").is_some()
            && window.find_all_by_role(Role::Note).len() == 2
    })
}

fn decided_review_session_with_unshown_comments(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing("Tighten socket error handling", "/repos/beta"),
        snapshot: SOCKET_PATCH.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: None,
            annotations: vec![
                annotation(
                    on_new("src/socket.rs", 4, 7),
                    "Return the error rather than logging it here.",
                ),
                annotation(
                    on_new("src/socket.rs", 40, 42),
                    "This caller still unwraps the bind.",
                ),
                annotation(
                    on_new("src/listener.rs", 12, 12),
                    "Retry the bind here instead.",
                ),
            ],
        },
    )?;
    open_from_done(harness, &id)?;
    harness.wait_until(
        "the diff is shown with its decision and all three comments",
        |window, _| {
            window.try_find("recorded-decision").is_some()
                && window.find_all_by_role(Role::Note).len() == 3
        },
    )
}

fn decided_review_session_with_comment_on_folded_context(
    harness: &mut Harness,
) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing("Raise the default retries", "/repos/beta"),
        snapshot: WIDE_CONTEXT_PATCH.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: None,
            annotations: vec![annotation(
                on_new("src/config.rs", 6, 6),
                "Read the timeout from the environment too.",
            )],
        },
    )?;
    open_from_done(harness, &id)?;
    harness.wait_until("the diff is shown with its comment inline", |window, _| {
        window.find_all_by_role(Role::Note).len() == 1
    })
}

fn decided_review_session_taller_than_the_window(harness: &mut Harness) -> anyhow::Result<()> {
    let added_lines: String = (1..=60)
        .map(|line| format!("+    retry_attempt({line});\n"))
        .collect();
    let id = harness.file(NewSession {
        filing: review_filing("Retry every bind attempt", "/repos/beta"),
        snapshot: format!(
            "diff --git a/src/retries.rs b/src/retries.rs\nnew file mode 100644\n--- /dev/null\n+++ b/src/retries.rs\n@@ -0,0 +1,60 @@\n{added_lines}"
        ),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::Approved,
            comment: None,
            annotations: Vec::new(),
        },
    )?;
    open_from_done(harness, &id)?;
    harness.wait_until("the diff is shown with its decision", |window, _| {
        window.try_find("recorded-decision").is_some()
            && window
                .try_find_by_label("Diff for src/retries.rs")
                .is_some()
    })
}

pub fn decided_annotate_session(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: annotate_filing("Draft the release plan", "/repos/alpha"),
        snapshot: RELEASE_PLAN.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::Approved,
            comment: None,
            annotations: vec![annotation(
                Anchor::File(file_lines("/repos/alpha/doc.md", 3, 3).into()),
                "Say why the queue comes first.",
            )],
        },
    )?;
    open_from_done(harness, &id)?;
    harness.wait_until("the doc is shown with its decision", |window, _| {
        window.try_find("recorded-decision").is_some()
            && window.find_all_by_role(Role::Note).len() == 1
    })
}

fn image_region_annotation(region: [u32; 4], comment: &str) -> Annotation {
    annotation(
        Anchor::File(FileSpan::narrowed_to_image_region(
            file_lines("/repos/alpha/doc.md", 5, 5),
            ImageRegion {
                image: "shots/queue.png".to_owned(),
                region: PixelRegion::try_from(region).expect("a region with area"),
            },
        )),
        comment,
    )
}

fn open_decided_doc_with_image_regions(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file_doc_with_images(
        annotate_filing("Redesign the queue", "/repos/alpha"),
        DOC_WITH_A_SCREENSHOT,
        &[("shots/queue.png", QUEUE_MOCK)],
    )?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: None,
            annotations: vec![
                image_region_annotation(
                    [20, 60, 340, 330],
                    "Collapse the repository groups without pending sessions.",
                ),
                image_region_annotation(
                    [480, 80, 600, 60],
                    "The highlight reads as a progress bar; use a row tint.",
                ),
            ],
        },
    )?;
    open_from_done(harness, &id)?;
    wait_for_shown_images(harness)?;
    harness.wait_until("the doc is shown with its decision", |window, _| {
        window.try_find("recorded-decision").is_some()
            && window.find_all_by_role(Role::Note).len() == 2
    })
}

fn decided_annotate_session_with_image_regions(harness: &mut Harness) -> anyhow::Result<()> {
    open_decided_doc_with_image_regions(harness)?;
    harness.wait_until("the image's regions are outlined", |window, _| {
        window.find_all(("image-region", 1usize)).len() == 1
    })
}

fn decided_lightbox_hovering_an_image_region(harness: &mut Harness) -> anyhow::Result<()> {
    open_decided_doc_with_image_regions(harness)?;
    harness.update_window(|window, cx| window.click(("drawn-image", 0usize), cx))?;
    harness.wait_until("the lightbox shows the image", |window, _| {
        window.try_find("lightbox-zoomed").is_some()
    })?;
    harness.update_window(|window, cx| {
        window
            .within("lightbox")
            .hover(("image-region", 0usize), cx)
    })?;
    harness.wait_until("the hovered region's comment is shown", |window, _| {
        window
            .within("lightbox")
            .try_find(AnnotationId::Recorded(0))
            .is_some()
    })
}

fn open_from_done(harness: &mut Harness, id: &SessionId) -> anyhow::Result<()> {
    harness.wait_until("Done is offered below the queue", |window, _| {
        window.try_find("show-done").is_some()
    })?;
    harness.update_window(|window, cx| window.click("show-done", cx))?;
    harness.wait_until("Done lists the decided session", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })
}

fn annotation(anchor: Anchor, comment: &str) -> Annotation {
    Annotation {
        anchor,
        quote: String::new(),
        comment: comment.to_owned(),
    }
}

fn on_old(file: &str, first: u32, last: u32) -> Anchor {
    Anchor::Diff(DiffLines::Old(file_lines(file, first, last)))
}

fn on_new(file: &str, first: u32, last: u32) -> Anchor {
    Anchor::Diff(DiffLines::New(file_lines(file, first, last)))
}
