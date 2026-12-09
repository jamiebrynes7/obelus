use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::component::ThemeMode;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, ElementId, InputEvent, Modifiers, MouseButton,
    MouseDownEvent, MouseUpEvent, Pixels, Point, ScrollDelta, TestAppContext, Window, point, px,
    size,
};
use obelus_app::test_support::{choose_verdict, listed_titles};
use obelus_app::{Appearance, Config};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::annotate_filing;
use obelus_protocol::test_support::file_lines;
use obelus_protocol::{
    Anchor, Annotation, AttachmentData, AttachmentDeclaration, AttachmentKind, FileSpan,
    ImageRegion, NewSession, PixelRegion, Ruling, SessionId, Verdict,
};
use obelusd::test_support::TestDaemon;

const QUEUE_MOCK: &[u8] = include_bytes!("fixtures/queue-mock.png");
const DOC: &str = "# Queue\n\n![the queue](queue.png)\n\nShip it.\n";
const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);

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

fn act<T>(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    action: impl FnOnce(&mut Window, &mut App) -> T,
) -> T {
    let acted = cx
        .update_window(window, |_, window, cx| action(window, cx))
        .unwrap();
    cx.run_until_parked();
    acted
}

fn show_doc_with_an_image(daemon: &TestDaemon, cx: &mut TestAppContext) -> AnyWindowHandle {
    file_and_show_doc_with_an_image(daemon, cx).0
}

fn file_doc_with_an_image(daemon: &TestDaemon) -> SessionId {
    file_doc_with(daemon, DOC)
}

fn file_doc_with(daemon: &TestDaemon, doc: &str) -> SessionId {
    let mut client =
        Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
            .unwrap();
    let id = client
        .create(NewSession {
            filing: annotate_filing("Queue redesign", "/repos/alpha"),
            snapshot: doc.to_owned(),
            description: None,
            attachments: vec![AttachmentDeclaration {
                name: "queue.png".to_owned(),
                kind: AttachmentKind::Image,
            }],
        })
        .unwrap();
    client
        .attach(
            id.clone(),
            "queue.png".to_owned(),
            AttachmentData::new(QUEUE_MOCK.to_vec()),
        )
        .unwrap();
    client.commit(id.clone()).unwrap();
    id
}

fn start_app(daemon: &TestDaemon, cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.executor().allow_parking();
    let config = Config {
        home: daemon.home(),
        user_home: None,
        reconnect_interval: RECONNECT_INTERVAL,
        appearance: Appearance::Fixed(ThemeMode::Light),
    };
    cx.update(|cx| obelus_app::start(&config, cx)).unwrap()
}

fn show_session(cx: &mut TestAppContext, window: AnyWindowHandle, id: &SessionId) {
    wait_until(cx, window, "the session is listed", |window, _| {
        !listed_titles(window).is_empty()
    });
    act(cx, window, |window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    });
    wait_until(cx, window, "the image is drawn", |window, _| {
        window.find_all("image-loading").is_empty()
            && window.find_all("image-decoding").is_empty()
            && !window.find_all("image-shown").is_empty()
    });
}

fn file_and_show_doc_with_an_image(
    daemon: &TestDaemon,
    cx: &mut TestAppContext,
) -> (AnyWindowHandle, SessionId) {
    let id = file_doc_with_an_image(daemon);
    let window = start_app(daemon, cx);
    show_session(cx, window, &id);
    (window, id)
}

fn open_lightbox(daemon: &TestDaemon, cx: &mut TestAppContext) -> AnyWindowHandle {
    let window = show_doc_with_an_image(daemon, cx);
    open_lightbox_in(cx, window);
    window
}

fn open_lightbox_in(cx: &mut TestAppContext, window: AnyWindowHandle) {
    act(cx, window, |window, cx| {
        window.click(("drawn-image", 0usize), cx)
    });
    wait_until(cx, window, "the lightbox is open", is_open);
}

fn is_open(window: &mut Window, _: &mut App) -> bool {
    window.try_find("lightbox-stage").is_some()
}

fn bounds_of(cx: &mut TestAppContext, window: AnyWindowHandle, id: &'static str) -> Bounds<Pixels> {
    act(cx, window, |window, cx| {
        window.render_frame(cx);
        window.find(id).bounds()
    })
}

#[gpui_kit::test]
fn clicking_a_drawn_image_opens_it_in_the_lightbox_instead_of_a_comment(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_lightbox(&daemon, cx);

    act(cx, window, |window, _| {
        assert!(window.find_all("annotation-comment").is_empty());
    });
}

#[gpui_kit::test]
fn escape_closes_the_lightbox(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_lightbox(&daemon, cx);

    act(cx, window, |window, cx| window.press("escape", cx));

    wait_until(cx, window, "the lightbox is closed", |window, cx| {
        !is_open(window, cx)
    });
}

#[gpui_kit::test]
fn a_press_on_the_image_keeps_the_lightbox_open_and_one_beside_it_closes_it(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let window = open_lightbox(&daemon, cx);

    act(cx, window, |window, cx| window.click("lightbox-stage", cx));
    act(cx, window, |window, cx| assert!(is_open(window, cx)));

    act(cx, window, |window, cx| {
        window.click_at("lightbox-viewport", point(px(4.), px(4.)), cx)
    });
    wait_until(cx, window, "the lightbox is closed", |window, cx| {
        !is_open(window, cx)
    });
}

const FRAMES_TO_SETTLE: usize = 8;

fn click_then_leave_undrawn(window: &mut Window, id: impl Into<ElementId>, cx: &mut App) {
    window.render_frame(cx);
    let position = window.find(id).bounds().center();
    window.dispatch_event(
        MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }
        .to_platform_input(),
        cx,
    );
    window.dispatch_event(
        MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count: 1,
        }
        .to_platform_input(),
        cx,
    );
}

fn draw_only_the_frames_the_window_asks_for(window: &mut Window, cx: &mut App) {
    window.draw(cx).clear(cx);
    for _ in 0..FRAMES_TO_SETTLE {
        if window.simulate_next_frame(cx) == 0 {
            return;
        }
        window.draw(cx).clear(cx);
    }
    panic!("the window still asks for frames after {FRAMES_TO_SETTLE}");
}

#[gpui_kit::test]
fn an_opened_lightbox_draws_its_image_without_further_input(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = show_doc_with_an_image(&daemon, cx);

    act(cx, window, |window, cx| {
        click_then_leave_undrawn(window, ("drawn-image", 0usize), cx);
        draw_only_the_frames_the_window_asks_for(window, cx);

        assert!(window.try_find("lightbox-stage").is_some());
        assert!(window.try_find("lightbox-zoomed").is_some());
    });
}

#[gpui_kit::test]
fn a_reopened_lightbox_places_a_region_card_by_its_measured_height_without_further_input(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let window = open_lightbox(&daemon, cx);
    draw_region(cx, window, (0.5, 0.9), (0.7, 0.98));
    comment_in_lightbox(cx, window, "crop the footer");
    wait_until(cx, window, "the comment is saved", |window, _| {
        !lightbox_has(window, "annotation-comment")
    });
    act(cx, window, |window, cx| window.press("escape", cx));
    wait_until(cx, window, "the lightbox is closed", |window, cx| {
        !is_open(window, cx)
    });

    let card = ("annotation", 0usize);
    act(cx, window, |window, cx| {
        click_then_leave_undrawn(window, ("drawn-image", 0usize), cx);
        draw_only_the_frames_the_window_asks_for(window, cx);
        let settled = window.within("lightbox").find(card).bounds();

        window.render_frame(cx);
        assert_eq!(settled, window.within("lightbox").find(card).bounds());
    });
}

fn assert_near(actual: Bounds<Pixels>, expected: Bounds<Pixels>) {
    let near = |a: Pixels, b: Pixels| (a - b).abs() <= px(1.);
    assert!(
        near(actual.origin.x, expected.origin.x)
            && near(actual.origin.y, expected.origin.y)
            && near(actual.size.width, expected.size.width)
            && near(actual.size.height, expected.size.height),
        "{actual:?} is not within a pixel of {expected:?}"
    );
}

#[gpui_kit::test]
fn the_zoom_tool_magnifies_around_the_click_and_the_pan_tool_drags_the_magnified_image(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let window = open_lightbox(&daemon, cx);
    let stage = bounds_of(cx, window, "lightbox-stage");
    let fitted = bounds_of(cx, window, "lightbox-zoomed");
    assert!(
        fitted.size.width == stage.size.width || fitted.size.height == stage.size.height,
        "{fitted:?} is not fitted to {stage:?}"
    );
    assert_near(fitted, Bounds::centered_at(stage.center(), fitted.size));

    act(cx, window, |window, cx| {
        window.click("lightbox-zoom", cx);
        window.click("lightbox-stage", cx);
    });
    let zoomed = bounds_of(cx, window, "lightbox-zoomed");
    assert_near(
        zoomed,
        Bounds::centered_at(
            fitted.center(),
            size(fitted.size.width * 2., fitted.size.height * 2.),
        ),
    );

    act(cx, window, |window, cx| {
        window.click_with_modifiers("lightbox-stage", Modifiers::alt(), cx);
    });
    assert_near(bounds_of(cx, window, "lightbox-zoomed"), fitted);

    act(cx, window, |window, cx| {
        window.click("lightbox-stage", cx);
        window.click("lightbox-pan", cx);
        let from = fitted.center();
        window.drag(from, point(from.x - px(40.), from.y + px(20.)), cx);
    });
    assert_near(
        bounds_of(cx, window, "lightbox-zoomed"),
        Bounds::new(
            point(zoomed.origin.x - px(40.), zoomed.origin.y + px(20.)),
            zoomed.size,
        ),
    );
}

#[gpui_kit::test]
fn deciding_with_an_unsaved_comment_closes_the_lightbox_to_reveal_it(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = show_doc_with_an_image(&daemon, cx);
    act(cx, window, |window, cx| window.click(("block", 2usize), cx));
    wait_until(cx, window, "the comment box is shown", |window, _| {
        !window.find_all("annotation-comment").is_empty()
    });
    act(cx, window, |window, cx| {
        window
            .within(("annotation", 0usize))
            .click("annotation-comment", cx);
        window.input("ship it when?", cx);
    });
    act(cx, window, |window, cx| {
        window.click(("drawn-image", 0usize), cx)
    });
    wait_until(cx, window, "the lightbox is open", is_open);

    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::Approved)
    });

    wait_until(
        cx,
        window,
        "the lightbox is closed and the unsaved comment shown",
        |window, cx| !is_open(window, cx) && !window.find_all("annotation-comment").is_empty(),
    );
}

fn share_of(bounds: Bounds<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    point(
        bounds.origin.x + bounds.size.width * x,
        bounds.origin.y + bounds.size.height * y,
    )
}

fn draw_region(cx: &mut TestAppContext, window: AnyWindowHandle, from: (f32, f32), to: (f32, f32)) {
    let image = bounds_of(cx, window, "lightbox-zoomed");
    act(cx, window, |window, cx| {
        window.drag(
            share_of(image, from.0, from.1),
            share_of(image, to.0, to.1),
            cx,
        )
    });
}

fn lightbox_has(window: &mut Window, id: impl Into<ElementId>) -> bool {
    window.within("lightbox").try_find(id).is_some()
}

fn comment_in_lightbox(cx: &mut TestAppContext, window: AnyWindowHandle, comment: &str) {
    type_region_comment(cx, window, comment);
    act(cx, window, |window, cx| {
        window
            .within(("annotation", 0usize))
            .click("save-annotation", cx)
    });
}

fn type_region_comment(cx: &mut TestAppContext, window: AnyWindowHandle, comment: &str) {
    wait_until(
        cx,
        window,
        "the region's comment box is in the lightbox",
        |window, _| lightbox_has(window, "annotation-comment"),
    );
    act(cx, window, |window, cx| {
        window
            .within(("annotation", 0usize))
            .click("annotation-comment", cx);
        window.input(comment, cx);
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
fn a_region_drawn_in_the_lightbox_reaches_the_decision_in_the_images_own_pixels(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = file_and_show_doc_with_an_image(&daemon, cx);
    open_lightbox_in(cx, window);
    act(cx, window, |window, cx| {
        window.click("lightbox-zoom", cx);
        window.click("lightbox-stage", cx);
        window.click("lightbox-region", cx);
    });

    draw_region(cx, window, (0.3, 0.3), (0.7, 0.7));
    comment_in_lightbox(cx, window, "crop the sidebar");

    wait_until(
        cx,
        window,
        "the saved region is outlined in the lightbox",
        |window, _| {
            lightbox_has(window, ("image-region", 0usize))
                && !lightbox_has(window, "annotation-comment")
        },
    );
    act(cx, window, |window, cx| window.press("escape", cx));
    wait_until(
        cx,
        window,
        "the region is outlined on the inline image",
        |window, cx| {
            !is_open(window, cx)
                && window
                    .within(("block", 1usize))
                    .try_find(("image-region", 0usize))
                    .is_some()
                && window.try_find(("annotation", 0usize)).is_some()
        },
    );
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });
    wait_until(cx, window, "the session is decided", |window, _| {
        window.try_find("nothing-to-review").is_some()
    });

    let decided = decision_json(&daemon, &id);
    let annotation = &decided["annotations"][0];
    assert_eq!(annotation["file"], "/repos/alpha/doc.md");
    assert_eq!(annotation["lines"], serde_json::json!([3, 3]));
    assert_eq!(annotation["image"], "queue.png");
    assert_eq!(annotation["quote"], "![the queue](queue.png)");
    assert_eq!(annotation["comment"], "crop the sidebar");
    let region: [i64; 4] = serde_json::from_value(annotation["region"].clone()).unwrap();
    let expected = [360, 216, 480, 288];
    assert!(
        region
            .iter()
            .zip(expected)
            .all(|(drawn, expected)| (drawn - expected).abs() <= 4),
        "{region:?} is not the middle of the zoomed-in 1200×720 image, {expected:?}"
    );
}

#[gpui_kit::test]
fn clicking_a_region_edits_its_comment_and_removing_it_in_the_margin_clears_its_outline(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let window = open_lightbox(&daemon, cx);
    draw_region(cx, window, (0.25, 0.25), (0.5, 0.5));
    comment_in_lightbox(cx, window, "crop the sidebar");
    wait_until(cx, window, "the comment is saved", |window, _| {
        !lightbox_has(window, "annotation-comment")
    });

    let image = bounds_of(cx, window, "lightbox-zoomed");
    act(cx, window, |window, cx| {
        let at = share_of(image, 0.375, 0.375);
        window.drag(at, at, cx)
    });
    wait_until(
        cx,
        window,
        "the region's comment is open to edit",
        |window, _| lightbox_has(window, "annotation-comment"),
    );
    act(cx, window, |window, cx| {
        window
            .within(("annotation", 0usize))
            .click("cancel-annotation", cx)
    });
    wait_until(cx, window, "the edit is cancelled", |window, _| {
        !lightbox_has(window, "annotation-comment")
            && lightbox_has(window, ("image-region", 0usize))
    });

    act(cx, window, |window, cx| window.press("escape", cx));
    wait_until(cx, window, "the lightbox is closed", |window, cx| {
        !is_open(window, cx)
    });
    act(cx, window, |window, cx| {
        window
            .within(("annotation", 0usize))
            .click("remove-annotation", cx)
    });
    open_lightbox_in(cx, window);
    act(cx, window, |window, _| {
        assert!(!lightbox_has(window, ("image-region", 0usize)));
        assert!(window.find_all(("image-region", 0usize)).is_empty());
    });
}

#[gpui_kit::test]
fn escape_in_a_blank_region_comment_discards_the_region_and_keeps_the_lightbox_open(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let window = open_lightbox(&daemon, cx);
    draw_region(cx, window, (0.25, 0.25), (0.5, 0.5));
    type_region_comment(cx, window, "");

    act(cx, window, |window, cx| window.press("escape", cx));
    wait_until(cx, window, "the region is discarded", |window, _| {
        !lightbox_has(window, "annotation-comment")
    });
    act(cx, window, |window, cx| {
        assert!(is_open(window, cx));
        assert!(!lightbox_has(window, ("image-region", 0usize)));
    });

    act(cx, window, |window, cx| window.press("escape", cx));
    wait_until(cx, window, "the lightbox is closed", |window, cx| {
        !is_open(window, cx)
    });
}

#[gpui_kit::test]
fn escape_in_a_region_comment_leaves_it_unsaved_and_a_second_escape_closes_the_lightbox(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = file_and_show_doc_with_an_image(&daemon, cx);
    open_lightbox_in(cx, window);
    draw_region(cx, window, (0.25, 0.25), (0.5, 0.5));
    type_region_comment(cx, window, "crop the sidebar");

    act(cx, window, |window, cx| {
        window.press("escape", cx);
        window.input(" and header", cx);
    });
    act(cx, window, |window, cx| {
        assert!(is_open(window, cx));
        assert!(lightbox_has(window, "unsaved-comment"));
    });

    act(cx, window, |window, cx| window.press("escape", cx));
    wait_until(cx, window, "the lightbox is closed", |window, cx| {
        !is_open(window, cx)
    });
    act(cx, window, |window, cx| {
        window
            .within(("annotation", 0usize))
            .click("save-annotation", cx)
    });
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });
    wait_until(cx, window, "the session is decided", |window, _| {
        window.try_find("nothing-to-review").is_some()
    });
    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0]["comment"],
        "crop the sidebar"
    );
}

#[gpui_kit::test]
fn a_decided_sessions_regions_are_outlined_inline_and_in_a_read_only_lightbox_that_shows_their_comments(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let id = file_doc_with_an_image(&daemon);
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .decide(
            id.clone(),
            Ruling {
                verdict: Verdict::ChangesRequested,
                comment: None,
                annotations: vec![Annotation {
                    anchor: Anchor::File(FileSpan::narrowed_to_image_region(
                        file_lines("/repos/alpha/doc.md", 3, 3),
                        ImageRegion {
                            image: "queue.png".to_owned(),
                            region: PixelRegion::try_from([360, 216, 480, 288]).unwrap(),
                        },
                    )),
                    quote: "![the queue](queue.png)".to_owned(),
                    comment: "crop the sidebar".to_owned(),
                }],
            },
        )
        .unwrap();
    let window = start_app(&daemon, cx);
    wait_until(cx, window, "Done is offered", |window, _| {
        window.try_find("show-done").is_some()
    });
    act(cx, window, |window, cx| window.click("show-done", cx));
    show_session(cx, window, &id);

    act(cx, window, |window, _| {
        assert!(
            window
                .within(("block", 1usize))
                .try_find(("image-region", 0usize))
                .is_some()
        );
    });
    open_lightbox_in(cx, window);
    act(cx, window, |window, _| {
        assert!(lightbox_has(window, ("image-region", 0usize)));
        assert!(lightbox_has(window, "lightbox-zoom"));
        assert!(lightbox_has(window, "lightbox-pan"));
        assert!(!lightbox_has(window, "lightbox-region"));
        assert!(!lightbox_has(window, ("recorded-annotation", 0usize)));
    });

    act(cx, window, |window, cx| {
        window
            .within("lightbox")
            .hover(("image-region", 0usize), cx)
    });
    wait_until(
        cx,
        window,
        "the hovered region's comment is shown",
        |window, _| {
            lightbox_has(window, ("recorded-annotation", 0usize))
                && window.find_all(("recorded-annotation", 0usize)).len() == 1
        },
    );

    act(cx, window, |window, cx| window.hover("close-lightbox", cx));
    wait_until(
        cx,
        window,
        "the comment is hidden once the pointer leaves its region",
        |window, _| !lightbox_has(window, ("recorded-annotation", 0usize)),
    );
}

#[gpui_kit::test]
fn an_image_in_a_sentence_is_drawn_below_it_and_opens_the_lightbox_while_the_text_takes_block_comments(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let id = file_doc_with(
        &daemon,
        "# Queue\n\nSee ![the queue](queue.png) for the layout.\n",
    );
    let window = start_app(&daemon, cx);
    show_session(cx, window, &id);
    act(cx, window, |window, _| {
        assert!(
            window
                .within(("block", 1usize))
                .try_find(("drawn-image", 0usize))
                .is_some()
        );
        assert!(window.try_find("comment-on-whole-image").is_none());
    });

    open_lightbox_in(cx, window);
    act(cx, window, |window, _| {
        assert!(window.find_all("annotation-comment").is_empty())
    });
    act(cx, window, |window, cx| window.press("escape", cx));
    wait_until(cx, window, "the lightbox is closed", |window, cx| {
        !is_open(window, cx)
    });

    act(cx, window, |window, cx| {
        window.click_at(("block", 1usize), point(px(4.), px(4.)), cx)
    });
    wait_until(
        cx,
        window,
        "the sentence's block takes a comment",
        |window, _| window.try_find("annotation-comment").is_some(),
    );
}

const DOC_OF_IMAGES: &str = "# Queue\n\n![first](queue.png)\n\nSee ![second](queue.png) and ![third](queue.png), then ![second](queue.png) again.\n\n| a | b |\n| - | - |\n| ![fourth](queue.png) | x |\n";

fn open_first_of_the_docs_images(
    cx: &mut TestAppContext,
    daemon: &TestDaemon,
) -> (AnyWindowHandle, SessionId) {
    let id = file_doc_with(daemon, DOC_OF_IMAGES);
    let window = start_app(daemon, cx);
    show_session(cx, window, &id);
    act(cx, window, |window, cx| {
        window
            .within(("block", 1usize))
            .click(("drawn-image", 0usize), cx)
    });
    wait_until(cx, window, "the lightbox is open", is_open);
    (window, id)
}

fn lightboxed_alt(cx: &mut TestAppContext, window: AnyWindowHandle) -> String {
    act(cx, window, |window, cx| {
        window.render_frame(cx);
        window.find("lightbox").label().unwrap().to_owned()
    })
}

fn step(cx: &mut TestAppContext, window: AnyWindowHandle, key: &str) -> String {
    act(cx, window, |window, cx| window.press(key, cx));
    lightboxed_alt(cx, window)
}

#[gpui_kit::test]
fn the_arrow_keys_step_through_a_docs_images_in_order_repeats_included_and_stop_at_either_end(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, _) = open_first_of_the_docs_images(cx, &daemon);
    assert_eq!(lightboxed_alt(cx, window), "first");

    let forward: Vec<_> = (0..5).map(|_| step(cx, window, "right")).collect();
    assert_eq!(forward, ["second", "third", "second", "fourth", "fourth"]);

    let back: Vec<_> = (0..5).map(|_| step(cx, window, "left")).collect();
    assert_eq!(back, ["second", "third", "second", "first", "first"]);

    act(cx, window, |window, cx| window.press("escape", cx));
    wait_until(cx, window, "the lightbox is closed", |window, cx| {
        !is_open(window, cx)
    });
}

#[gpui_kit::test]
fn the_arrow_keys_in_a_region_comment_move_its_caret_and_leave_the_image_open(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = open_first_of_the_docs_images(cx, &daemon);
    assert_eq!(step(cx, window, "right"), "second");
    draw_region(cx, window, (0.25, 0.25), (0.5, 0.5));
    type_region_comment(cx, window, "ab");

    act(cx, window, |window, cx| {
        window.press("left", cx);
        window.input("X", cx);
    });
    assert_eq!(lightboxed_alt(cx, window), "second");

    act(cx, window, |window, cx| {
        window
            .within(("annotation", 0usize))
            .click("save-annotation", cx)
    });
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });
    wait_until(cx, window, "the session is decided", |window, _| {
        window.try_find("nothing-to-review").is_some()
    });
    let decided = decision_json(&daemon, &id);
    assert_eq!(decided["annotations"][0]["comment"], "aXb");
    assert_eq!(decided["annotations"][0]["quote"], "![second](queue.png)");
}

#[gpui_kit::test]
fn stepping_from_a_repeated_image_starts_from_the_copy_that_was_clicked(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = open_first_of_the_docs_images(cx, &daemon);
    act(cx, window, |window, cx| window.press("escape", cx));
    wait_until(cx, window, "the lightbox is closed", |window, cx| {
        !is_open(window, cx)
    });

    act(cx, window, |window, cx| {
        window.scroll(
            "markdown-doc",
            ScrollDelta::Pixels(point(px(0.), px(-1200.))),
            cx,
        )
    });
    act(cx, window, |window, cx| {
        window.render_frame(cx);
        window
            .within(("block", 2usize))
            .click(("drawn-image", 2usize), cx)
    });
    wait_until(cx, window, "the lightbox is open", is_open);

    assert_eq!(step(cx, window, "right"), "fourth");
    assert_eq!(step(cx, window, "left"), "second");
    assert_eq!(step(cx, window, "left"), "third");
}
