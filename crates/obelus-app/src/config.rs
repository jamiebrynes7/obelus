use std::time::Duration;

use obelus_protocol::Home;

const DEFAULT_RECONNECT_INTERVAL: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub home: Home,
    pub reconnect_interval: Duration,
}

impl Config {
    pub fn new(home: Home) -> Self {
        Self {
            home,
            reconnect_interval: DEFAULT_RECONNECT_INTERVAL,
        }
    }
}
