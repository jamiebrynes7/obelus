use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, App, AppContext as _, TestAppContext, Window};

pub const UI_DEADLINE: Duration = Duration::from_secs(10);
pub const UI_POLL: Duration = Duration::from_millis(10);
const UI_SETTLE: Duration = Duration::from_millis(200);

pub fn poll_until(what: &str, is_met: impl FnMut() -> anyhow::Result<bool>) -> anyhow::Result<()> {
    poll_until_within(UI_DEADLINE, what, is_met)
}

fn poll_until_within(
    deadline: Duration,
    what: &str,
    mut is_met: impl FnMut() -> anyhow::Result<bool>,
) -> anyhow::Result<()> {
    let give_up_at = Instant::now() + deadline;
    loop {
        if is_met()? {
            return Ok(());
        }
        anyhow::ensure!(
            Instant::now() < give_up_at,
            "timed out waiting until {what}"
        );
        thread::sleep(UI_POLL);
    }
}

#[track_caller]
pub fn wait_until(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    what: &str,
    mut condition: impl FnMut(&mut Window, &mut App) -> bool,
) {
    let waited = poll_until(what, || {
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            condition(window, cx)
        })
    });
    if let Err(error) = waited {
        panic!("{error:#}");
    }
}

#[track_caller]
pub fn settle(cx: &mut TestAppContext, window: AnyWindowHandle) {
    settle_holding(cx, window, "the window stays open", |_, _| true);
}

#[track_caller]
pub fn settle_holding(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    what: &str,
    mut holds: impl FnMut(&mut Window, &mut App) -> bool,
) {
    let held = hold_within(UI_SETTLE, what, || {
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            holds(window, cx)
        })
    });
    if let Err(error) = held {
        panic!("{error:#}");
    }
}

fn hold_within(
    duration: Duration,
    what: &str,
    mut holds: impl FnMut() -> anyhow::Result<bool>,
) -> anyhow::Result<()> {
    let held_until = Instant::now() + duration;
    loop {
        anyhow::ensure!(holds()?, "it stopped being true that {what}");
        if Instant::now() >= held_until {
            return Ok(());
        }
        thread::sleep(UI_POLL);
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{hold_within, poll_until_within};

    const SHORT_DEADLINE: Duration = Duration::from_millis(50);
    const LONGER_THAN_ANY_TEST: Duration = Duration::from_secs(600);

    #[test]
    fn a_condition_already_met_returns_on_the_first_check() {
        let mut checks = 0;
        poll_until_within(SHORT_DEADLINE, "met", || {
            checks += 1;
            Ok(true)
        })
        .unwrap();
        assert_eq!(checks, 1);
    }

    #[test]
    fn an_error_from_the_check_ends_the_wait_with_that_error() {
        let mut checks = 0;
        let error = poll_until_within(SHORT_DEADLINE, "met", || {
            checks += 1;
            anyhow::bail!("the window closed")
        })
        .unwrap_err();
        assert_eq!(error.to_string(), "the window closed");
        assert_eq!(checks, 1);
    }

    #[test]
    fn a_condition_met_later_is_waited_for() {
        let mut checks = 0;
        poll_until_within(LONGER_THAN_ANY_TEST, "met", || {
            checks += 1;
            Ok(checks == 3)
        })
        .unwrap();
        assert_eq!(checks, 3);
    }

    #[test]
    fn a_condition_never_met_times_out_naming_what_was_awaited() {
        let error =
            poll_until_within(SHORT_DEADLINE, "the session is listed", || Ok(false)).unwrap_err();
        assert_eq!(
            error.to_string(),
            "timed out waiting until the session is listed"
        );
    }

    #[test]
    fn a_deadline_already_passed_still_checks_the_condition_once() {
        let mut checks = 0;
        poll_until_within(Duration::ZERO, "met", || {
            checks += 1;
            Ok(false)
        })
        .unwrap_err();
        assert_eq!(checks, 1);
    }

    #[test]
    fn a_hold_that_keeps_holding_lasts_its_whole_duration() {
        let started = Instant::now();
        let mut checks = 0;
        hold_within(SHORT_DEADLINE, "held", || {
            checks += 1;
            Ok(true)
        })
        .unwrap();
        assert!(started.elapsed() >= SHORT_DEADLINE);
        assert!(checks > 1);
    }

    #[test]
    fn a_hold_that_breaks_fails_at_once_naming_what_should_have_held() {
        let mut checks = 0;
        let error = hold_within(LONGER_THAN_ANY_TEST, "the actions are shown", || {
            checks += 1;
            Ok(checks < 3)
        })
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "it stopped being true that the actions are shown"
        );
        assert_eq!(checks, 3);
    }

    #[test]
    fn an_error_from_the_check_ends_the_hold_with_that_error() {
        let error = hold_within(SHORT_DEADLINE, "held", || {
            anyhow::bail!("the window closed")
        })
        .unwrap_err();
        assert_eq!(error.to_string(), "the window closed");
    }

    #[test]
    fn a_hold_with_no_duration_still_checks_once() {
        let mut checks = 0;
        hold_within(Duration::ZERO, "held", || {
            checks += 1;
            Ok(true)
        })
        .unwrap();
        assert_eq!(checks, 1);
    }
}
