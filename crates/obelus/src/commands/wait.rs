use std::thread;
use std::time::{Duration, SystemTime};

use obelus_client::{Client, ConnectOptions};
use obelus_protocol::SessionId;

use crate::failure::Failure;
use crate::output::{Decided, Pending, Waited};

const POLL_INTERVAL: Duration = Duration::from_secs(1);
const POLL_REPLY_FLOOR: Duration = Duration::from_secs(1);
const POLL_REPLY_CEILING: Duration = Duration::from_secs(5);
const RESTART_GRACE: Duration = Duration::from_secs(5);
const RESTART_RETRY_INTERVAL: Duration = Duration::from_millis(250);

pub fn wait(id: String, timeout: Option<Duration>) -> Result<Waited, Failure> {
    let id = SessionId::try_from(id).map_err(|error| Failure::Usage(error.to_string()))?;
    let deadline = timeout.and_then(|timeout| SystemTime::now().checked_add(timeout));
    let mut restart_grace = RestartGrace::default();
    loop {
        let reply_timeout = poll_reply_timeout(deadline, SystemTime::now());
        let connected = Client::connect_with_options(
            ConnectOptions::default().default_reply_timeout(reply_timeout),
        );
        let mut client = match connected {
            Ok(client) => client,
            Err(error) if error.is_not_running() => {
                let Some(pause) = restart_grace.retry_pause(deadline, SystemTime::now()) else {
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
        let pause = match deadline {
            None => POLL_INTERVAL,
            Some(deadline) => match deadline.duration_since(SystemTime::now()) {
                Err(_) | Ok(Duration::ZERO) => return Ok(Waited::Pending(Pending::new(id))),
                Ok(remaining) => remaining.min(POLL_INTERVAL),
            },
        };
        thread::sleep(pause);
    }
}

fn poll_reply_timeout(deadline: Option<SystemTime>, now: SystemTime) -> Duration {
    let Some(deadline) = deadline else {
        return POLL_REPLY_CEILING;
    };
    deadline
        .duration_since(now)
        .unwrap_or(Duration::ZERO)
        .clamp(POLL_REPLY_FLOOR, POLL_REPLY_CEILING)
}

#[derive(Default)]
struct RestartGrace {
    not_running_since: Option<SystemTime>,
}

impl RestartGrace {
    fn retry_pause(&mut self, deadline: Option<SystemTime>, now: SystemTime) -> Option<Duration> {
        let since = *self.not_running_since.get_or_insert(now);
        let grace_ends = since.checked_add(RESTART_GRACE)?;
        let give_up_at = deadline.map_or(grace_ends, |deadline| deadline.min(grace_ends));
        match give_up_at.duration_since(now) {
            Err(_) | Ok(Duration::ZERO) => None,
            Ok(left) => Some(left.min(RESTART_RETRY_INTERVAL)),
        }
    }

    fn connected(&mut self) {
        self.not_running_since = None;
    }
}

pub fn parse_timeout(text: &str) -> Result<Duration, String> {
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
            poll_reply_timeout(None, SystemTime::UNIX_EPOCH),
            POLL_REPLY_CEILING
        );
    }

    #[test]
    fn a_poll_is_bounded_by_the_time_left_before_the_deadline() {
        let now = SystemTime::UNIX_EPOCH;
        let time_left = Duration::from_millis(2500);

        assert_eq!(poll_reply_timeout(Some(now + time_left), now), time_left);
    }

    #[test]
    fn a_distant_deadline_still_bounds_a_poll_by_the_ceiling() {
        let now = SystemTime::UNIX_EPOCH;

        assert_eq!(
            poll_reply_timeout(Some(now + Duration::from_secs(3600)), now),
            POLL_REPLY_CEILING
        );
    }

    #[test]
    fn a_poll_at_or_past_the_deadline_still_gets_the_floor() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(10);

        for deadline in [
            now,
            now - Duration::from_secs(1),
            now + Duration::from_millis(1),
        ] {
            assert_eq!(poll_reply_timeout(Some(deadline), now), POLL_REPLY_FLOOR);
        }
    }

    fn not_running_since(since: SystemTime) -> RestartGrace {
        let mut grace = RestartGrace::default();
        grace.retry_pause(None, since);
        grace
    }

    #[test]
    fn a_daemon_not_running_is_retried_at_the_retry_interval_within_the_grace() {
        let since = SystemTime::UNIX_EPOCH;
        let mut grace = RestartGrace::default();

        assert_eq!(grace.retry_pause(None, since), Some(RESTART_RETRY_INTERVAL));
        assert_eq!(
            grace.retry_pause(None, since + RESTART_GRACE - Duration::from_millis(100)),
            Some(Duration::from_millis(100))
        );
    }

    #[test]
    fn a_daemon_not_running_is_given_up_on_once_the_grace_runs_out() {
        let since = SystemTime::UNIX_EPOCH;

        for later in [RESTART_GRACE, RESTART_GRACE * 2] {
            assert_eq!(
                not_running_since(since).retry_pause(None, since + later),
                None
            );
        }
    }

    #[test]
    fn a_connect_between_outages_gives_the_next_outage_a_fresh_grace() {
        let since = SystemTime::UNIX_EPOCH;
        let mut grace = not_running_since(since);
        grace.retry_pause(None, since + Duration::from_secs(4));

        grace.connected();

        assert_eq!(
            grace.retry_pause(None, since + Duration::from_secs(8)),
            Some(RESTART_RETRY_INTERVAL)
        );
    }

    #[test]
    fn the_grace_never_extends_the_deadline() {
        let since = SystemTime::UNIX_EPOCH;
        let deadline = since + Duration::from_millis(100);

        assert_eq!(
            RestartGrace::default().retry_pause(Some(since), since),
            None
        );
        assert_eq!(
            RestartGrace::default().retry_pause(Some(deadline), since),
            Some(Duration::from_millis(100))
        );
        assert_eq!(
            not_running_since(since).retry_pause(Some(deadline), deadline),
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
