use std::thread;
use std::time::{Duration, Instant};

use obelus_client::{Client, ClientError, ConnectOptions};
use obelus_protocol::SessionId;

use crate::failure::Failure;
use crate::output::{Decided, Output, Pending};

const POLL_INTERVAL: Duration = Duration::from_secs(1);
const POLL_REPLY_FLOOR: Duration = Duration::from_secs(1);
const POLL_REPLY_CEILING: Duration = Duration::from_secs(5);
const RESTART_GRACE: Duration = Duration::from_secs(5);
const RESTART_RETRY_INTERVAL: Duration = Duration::from_millis(250);

pub(crate) enum Waited {
    Decided(Decided),
    Pending(Pending),
}

impl From<Waited> for Output {
    fn from(waited: Waited) -> Self {
        match waited {
            Waited::Decided(decided) => Self::Decided(decided),
            Waited::Pending(pending) => Self::Pending(pending),
        }
    }
}

pub(crate) fn wait(id: SessionId, timeout: Option<Duration>) -> Result<Waited, Failure> {
    let deadline = Deadline::after(timeout, Instant::now());
    let mut restart_grace = RestartGrace::default();
    loop {
        let reply_timeout = deadline.poll_reply_timeout(Instant::now());
        let connected = Client::connect_with_options(
            ConnectOptions::default().default_reply_timeout(reply_timeout),
        );
        let mut client = match connected {
            Ok(client) => client,
            Err(error @ ClientError::NotRunning { .. }) => {
                let Some(pause) = restart_grace.retry_pause(deadline, Instant::now()) else {
                    return Err(error.into());
                };
                thread::sleep(pause);
                continue;
            }
            Err(error) => return Err(error.into()),
        };
        restart_grace.connected();
        if let Some(decision) = client.decision(id.clone())? {
            return Ok(Waited::Decided(Decided::new(id, decision)));
        }
        let pause = match deadline.remaining(Instant::now()) {
            None => POLL_INTERVAL,
            Some(Duration::ZERO) => return Ok(Waited::Pending(Pending::new(id))),
            Some(remaining) => remaining.min(POLL_INTERVAL),
        };
        thread::sleep(pause);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Deadline {
    At(Instant),
    Never,
}

impl Deadline {
    fn after(timeout: Option<Duration>, now: Instant) -> Self {
        timeout
            .and_then(|timeout| now.checked_add(timeout))
            .map_or(Self::Never, Self::At)
    }

    fn remaining(self, now: Instant) -> Option<Duration> {
        match self {
            Self::At(at) => Some(at.saturating_duration_since(now)),
            Self::Never => None,
        }
    }

    fn earlier(self, other: Instant) -> Instant {
        match self {
            Self::At(at) => at.min(other),
            Self::Never => other,
        }
    }

    fn poll_reply_timeout(self, now: Instant) -> Duration {
        self.remaining(now).map_or(POLL_REPLY_CEILING, |remaining| {
            remaining.clamp(POLL_REPLY_FLOOR, POLL_REPLY_CEILING)
        })
    }
}

#[derive(Default)]
struct RestartGrace {
    not_running_since: Option<Instant>,
}

impl RestartGrace {
    fn retry_pause(&mut self, deadline: Deadline, now: Instant) -> Option<Duration> {
        let since = *self.not_running_since.get_or_insert(now);
        let give_up_at = deadline.earlier(since.checked_add(RESTART_GRACE)?);
        match give_up_at.saturating_duration_since(now) {
            Duration::ZERO => None,
            left => Some(left.min(RESTART_RETRY_INTERVAL)),
        }
    }

    fn connected(&mut self) {
        self.not_running_since = None;
    }
}

pub(crate) fn parse_timeout(text: &str) -> Result<Duration, String> {
    if let Ok(seconds) = text.parse::<u64>() {
        return Ok(Duration::from_secs(seconds));
    }
    let duration = text
        .parse::<jiff::SignedDuration>()
        .map_err(|error| format!("expected seconds or a duration such as 30s or 5m: {error}"))?;
    Duration::try_from(duration).map_err(|_| format!("{text} is negative"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wait_without_a_deadline_bounds_each_poll_by_the_ceiling() {
        assert_eq!(
            Deadline::Never.poll_reply_timeout(Instant::now()),
            POLL_REPLY_CEILING
        );
    }

    #[test]
    fn a_wait_whose_timeout_overflows_the_clock_has_no_deadline() {
        let now = Instant::now();

        assert_eq!(Deadline::after(Some(Duration::MAX), now), Deadline::Never);
        assert_eq!(Deadline::after(None, now), Deadline::Never);
    }

    #[test]
    fn a_poll_is_bounded_by_the_time_left_before_the_deadline() {
        let now = Instant::now();
        let time_left = Duration::from_millis(2500);

        assert_eq!(
            Deadline::after(Some(time_left), now).poll_reply_timeout(now),
            time_left
        );
    }

    #[test]
    fn a_distant_deadline_still_bounds_a_poll_by_the_ceiling() {
        let now = Instant::now();

        assert_eq!(
            Deadline::after(Some(Duration::from_secs(3600)), now).poll_reply_timeout(now),
            POLL_REPLY_CEILING
        );
    }

    #[test]
    fn a_poll_at_or_past_the_deadline_still_gets_the_floor() {
        let start = Instant::now();
        let now = start + Duration::from_secs(10);

        for deadline in [now, start, now + Duration::from_millis(1)] {
            assert_eq!(
                Deadline::At(deadline).poll_reply_timeout(now),
                POLL_REPLY_FLOOR
            );
        }
    }

    #[test]
    fn the_time_left_reaches_zero_at_the_deadline_and_stays_there() {
        let now = Instant::now();
        let deadline = Deadline::after(Some(Duration::from_secs(1)), now);

        assert_eq!(deadline.remaining(now), Some(Duration::from_secs(1)));
        assert_eq!(
            deadline.remaining(now + Duration::from_secs(1)),
            Some(Duration::ZERO)
        );
        assert_eq!(
            deadline.remaining(now + Duration::from_secs(2)),
            Some(Duration::ZERO)
        );
        assert_eq!(Deadline::Never.remaining(now), None);
    }

    fn not_running_since(since: Instant) -> RestartGrace {
        let mut grace = RestartGrace::default();
        grace.retry_pause(Deadline::Never, since);
        grace
    }

    #[test]
    fn a_daemon_not_running_is_retried_at_the_retry_interval_within_the_grace() {
        let since = Instant::now();
        let mut grace = RestartGrace::default();

        assert_eq!(
            grace.retry_pause(Deadline::Never, since),
            Some(RESTART_RETRY_INTERVAL)
        );
        assert_eq!(
            grace.retry_pause(
                Deadline::Never,
                since + RESTART_GRACE - Duration::from_millis(100)
            ),
            Some(Duration::from_millis(100))
        );
    }

    #[test]
    fn a_daemon_not_running_is_given_up_on_once_the_grace_runs_out() {
        let since = Instant::now();

        for later in [RESTART_GRACE, RESTART_GRACE * 2] {
            assert_eq!(
                not_running_since(since).retry_pause(Deadline::Never, since + later),
                None
            );
        }
    }

    #[test]
    fn a_connect_between_outages_gives_the_next_outage_a_fresh_grace() {
        let since = Instant::now();
        let mut grace = not_running_since(since);
        grace.retry_pause(Deadline::Never, since + Duration::from_secs(4));

        grace.connected();

        assert_eq!(
            grace.retry_pause(Deadline::Never, since + Duration::from_secs(8)),
            Some(RESTART_RETRY_INTERVAL)
        );
    }

    #[test]
    fn the_grace_never_extends_the_deadline() {
        let since = Instant::now();
        let deadline = since + Duration::from_millis(100);

        assert_eq!(
            RestartGrace::default().retry_pause(Deadline::At(since), since),
            None
        );
        assert_eq!(
            RestartGrace::default().retry_pause(Deadline::At(deadline), since),
            Some(Duration::from_millis(100))
        );
        assert_eq!(
            not_running_since(since).retry_pause(Deadline::At(deadline), deadline),
            None
        );
    }

    #[test]
    fn a_bare_number_is_seconds() {
        assert_eq!(parse_timeout("0"), Ok(Duration::ZERO));
        assert_eq!(parse_timeout("90"), Ok(Duration::from_secs(90)));
    }

    #[test]
    fn a_friendly_or_iso_duration_is_accepted() {
        assert_eq!(parse_timeout("1h30m"), Ok(Duration::from_secs(5400)));
        assert_eq!(parse_timeout("PT5S"), Ok(Duration::from_secs(5)));
        assert_eq!(parse_timeout("250ms"), Ok(Duration::from_millis(250)));
    }

    #[test]
    fn a_negative_or_unitless_fraction_is_rejected() {
        assert_eq!(parse_timeout("-5s"), Err("-5s is negative".to_owned()));
        assert!(parse_timeout("1.5").is_err());
        assert!(parse_timeout("soon").is_err());
    }
}
