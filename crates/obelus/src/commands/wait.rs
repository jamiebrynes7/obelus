use std::thread;
use std::time::{Duration, SystemTime};

use obelus_client::Client;
use obelus_protocol::SessionId;

use crate::commands::socket::obelusd_socket;
use crate::failure::Failure;
use crate::output::{Decided, Pending, Waited};

const POLL_INTERVAL: Duration = Duration::from_secs(1);
const POLL_REPLY_FLOOR: Duration = Duration::from_secs(1);
const POLL_REPLY_CEILING: Duration = Duration::from_secs(5);

pub fn wait(id: String, timeout: Option<Duration>) -> Result<Waited, Failure> {
    let id = SessionId::try_from(id).map_err(|error| Failure::Usage(error.to_string()))?;
    let socket = obelusd_socket()?;
    let deadline = timeout.and_then(|timeout| SystemTime::now().checked_add(timeout));
    loop {
        let reply_timeout = poll_reply_timeout(deadline, SystemTime::now());
        let mut client = Client::connect_with_default_reply_timeout(&socket, reply_timeout)?;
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
