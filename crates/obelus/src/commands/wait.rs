use std::thread;
use std::time::{Duration, SystemTime};

use obelus_client::Client;
use obelus_protocol::SessionId;

use crate::commands::socket::obelusd_socket;
use crate::failure::Failure;
use crate::output::{Decided, Pending, Waited};

const POLL_INTERVAL: Duration = Duration::from_secs(1);

pub fn wait(id: String, timeout: Option<Duration>) -> Result<Waited, Failure> {
    let id = SessionId::try_from(id).map_err(|error| Failure::Usage(error.to_string()))?;
    let socket = obelusd_socket()?;
    let deadline = timeout.and_then(|timeout| SystemTime::now().checked_add(timeout));
    loop {
        if let Some(decision) = Client::connect(&socket)?.decision(id.clone())? {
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
