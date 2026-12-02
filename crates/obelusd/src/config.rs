use std::time::Duration;

use obelus_protocol::Home;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const DEFAULT_RETENTION: Duration = DAY.saturating_mul(30);
const DEFAULT_PRUNE_EVERY: Duration = DAY;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub home: Home,
    pub retention: Duration,
    pub prune_every: Duration,
}

impl Config {
    pub fn new(home: Home) -> Self {
        Self {
            home,
            retention: DEFAULT_RETENTION,
            prune_every: DEFAULT_PRUNE_EVERY,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decided_sessions_are_kept_thirty_days_and_pruned_daily_by_default() {
        let config = Config::new(Home::new("/home"));

        assert_eq!(config.retention, Duration::from_secs(30 * 24 * 60 * 60));
        assert_eq!(config.prune_every, Duration::from_secs(24 * 60 * 60));
    }
}
