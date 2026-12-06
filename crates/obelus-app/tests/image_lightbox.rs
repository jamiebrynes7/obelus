use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::component::ThemeMode;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, ElementId, Modifiers, Pixels, TestAppContext, Window,
    point, px, size,
};
use obelus_app::test_support::{choose_verdict, listed_titles};
use obelus_app::{Appearance, Config};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::annotate_filing;
use obelus_protocol::{AttachmentData, AttachmentDeclaration, AttachmentKind, NewSession, Verdict};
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
    let mut client =
        Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
            .unwrap();
    let id = client
        .create(NewSession {
            filing: annotate_filing("Queue redesign", "/repos/alpha"),
            snapshot: DOC.to_owned(),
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
    cx.executor().allow_parking();
    let config = Config {
        home: daemon.home(),
        user_home: None,
        reconnect_interval: RECONNECT_INTERVAL,
        appearance: Appearance::Fixed(ThemeMode::Light),
    };
    let window = cx.update(|cx| obelus_app::start(&config, cx)).unwrap();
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
    window
}

fn open_lightbox(daemon: &TestDaemon, cx: &mut TestAppContext) -> AnyWindowHandle {
    let window = show_doc_with_an_image(daemon, cx);
    act(cx, window, |window, cx| {
        window.click(("drawn-image", 0usize), cx)
    });
    wait_until(cx, window, "the lightbox is open", is_open);
    window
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
