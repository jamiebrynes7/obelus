use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, App, AppContext as _, TestAppContext, Window};

pub const UI_DEADLINE: Duration = Duration::from_secs(10);
pub const UI_POLL: Duration = Duration::from_millis(10);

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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::poll_until_within;

    const SHORT_DEADLINE: Duration = Duration::from_millis(50);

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
        poll_until_within(SHORT_DEADLINE, "met", || {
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
}
