use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::component::ThemeMode;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AnyWindowHandle, App, AppContext, ElementId, Role, TestAppContext, Window};
use obelus_app::{Appearance, Config};
use obelus_protocol::test_support::annotate_session;
use obelus_protocol::{SessionId, Verdict};
use serde_json::{Value, json};

use crate::support::{TestDaemon, TestDaemonExt, stderr};

const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const DEADLINE: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(10);
const DECIDED_AT: &str = "2027-03-04T05:06:07Z";
const LONGER_THAN_A_POLL: Duration = Duration::from_millis(1500);

struct Reviewer<'a> {
    cx: &'a mut TestAppContext,
    window: AnyWindowHandle,
}

impl Reviewer<'_> {
    fn act(&mut self, action: impl FnOnce(&mut Window, &mut App)) {
        self.cx
            .update_window(self.window, |_, window, cx| action(window, cx))
            .unwrap();
    }

    fn wait_until(&mut self, what: &str, mut condition: impl FnMut(&Window) -> bool) {
        let give_up_at = Instant::now() + DEADLINE;
        loop {
            self.cx.run_until_parked();
            let met = self
                .cx
                .update_window(self.window, |_, window, cx| {
                    window.render_frame(cx);
                    condition(window)
                })
                .unwrap();
            if met {
                return;
            }
            assert!(
                Instant::now() < give_up_at,
                "timed out waiting until {what}"
            );
            thread::sleep(POLL);
        }
    }

    fn decide(&mut self, id: &SessionId, comment: &str, verdict: Verdict) {
        let row = ElementId::Name(id.as_str().to_owned().into());
        self.wait_until("the session is listed", |window| {
            window.try_find(row.clone()).is_some()
        });
        self.act(|window, cx| window.click(row.clone(), cx));
        self.wait_until("the decision actions are shown", |window| {
            window
                .try_find("decision-actions")
                .is_some_and(|bar| bar.visible())
        });
        self.act(|window, cx| {
            window.click("comment-toggle", cx);
            window.click("decision-comment", cx);
            window.input(comment, cx);
            choose_verdict(window, cx, verdict);
        });
        self.wait_until("the session leaves the pending list", |window| {
            window.try_find(row.clone()).is_none()
        });
    }

    fn listed(&mut self) -> usize {
        let mut listed = 0;
        self.act(|window, cx| {
            window.render_frame(cx);
            listed = window.find_all_by_role(Role::ListItem).len();
        });
        listed
    }
}

fn spawn_wait(daemon: &TestDaemon, id: &SessionId) -> Child {
    Command::new(env!("CARGO_BIN_EXE_obelus"))
        .arg("wait")
        .arg(id.as_str())
        .env("OBELUS_HOME", daemon.root())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

fn output_within(mut waiting: Child, deadline: Duration) -> Output {
    let give_up_at = Instant::now() + deadline;
    while waiting.try_wait().unwrap().is_none() {
        if Instant::now() >= give_up_at {
            waiting.kill().unwrap();
            panic!("wait did not exit within {deadline:?}");
        }
        thread::sleep(Duration::from_millis(20));
    }
    waiting.wait_with_output().unwrap()
}

fn printed_decision(waiting: Child) -> Value {
    let output = output_within(waiting, DEADLINE);
    assert!(output.status.success(), "{}", stderr(&output));
    serde_json::from_slice(&output.stdout).unwrap()
}

#[gpui_kit::test]
fn each_button_releases_a_running_wait_with_its_decision_and_the_overall_comment(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let decisions = [
        (Verdict::Approved, "approved", "Ship it"),
        (
            Verdict::ChangesRequested,
            "changes_requested",
            "Split the commit",
        ),
        (Verdict::Dismissed, "dismissed", "Superseded"),
    ];
    let filed: Vec<_> = decisions
        .iter()
        .map(|(_, decision, _)| {
            let id = daemon
                .client()
                .create(annotate_session(decision, "/repo"))
                .unwrap();
            let waiting = spawn_wait(&daemon, &id);
            (id, waiting)
        })
        .collect();
    thread::sleep(LONGER_THAN_A_POLL);
    cx.executor().allow_parking();
    let config = Config {
        home: daemon.home(),
        reconnect_interval: RECONNECT_INTERVAL,
        appearance: Appearance::Fixed(ThemeMode::Light),
    };
    let window = cx.update(|cx| obelus_app::start(&config, cx)).unwrap();
    let mut reviewer = Reviewer { cx, window };

    for ((id, mut waiting), (verdict, decision, comment)) in filed.into_iter().zip(decisions) {
        assert!(
            waiting.try_wait().unwrap().is_none(),
            "wait returned before a decision"
        );
        daemon.clock().set(DECIDED_AT.parse().unwrap());
        reviewer.decide(&id, comment, verdict);

        assert_eq!(
            printed_decision(waiting),
            json!({
                "id": id.as_str(),
                "decision": decision,
                "decided_at": DECIDED_AT,
                "comment": comment,
                "annotations": [],
            })
        );
    }
    assert_eq!(reviewer.listed(), 0);
}

fn choose_verdict(window: &mut Window, cx: &mut App, verdict: Verdict) {
    let label = match verdict {
        Verdict::Approved => "Approve",
        Verdict::ChangesRequested => "Request changes",
        Verdict::Dismissed => "Dismiss",
    };
    window.within("verdicts").click("popup", cx);
    let mut menu = window.within("popup-menu");
    let item = menu.find_by_label(label).path().last().cloned().unwrap();
    menu.click(item, cx);
    window.click("decide", cx);
}
