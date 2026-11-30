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
