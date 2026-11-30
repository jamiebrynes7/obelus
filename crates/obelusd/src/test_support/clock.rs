use std::sync::{Mutex, MutexGuard};

use jiff::{SignedDuration, Timestamp};

use crate::Clock;

const START: Timestamp = Timestamp::constant(1_798_761_600, 0);
const TICK: SignedDuration = SignedDuration::from_millis(1);

pub struct TestClock {
    next_reading: Mutex<Timestamp>,
}

impl TestClock {
    pub fn new() -> Self {
        Self {
            next_reading: Mutex::new(START),
        }
    }

    pub fn set(&self, now: Timestamp) {
        *self.lock() = now;
    }

    fn lock(&self) -> MutexGuard<'_, Timestamp> {
        self.next_reading.lock().expect("test clock lock poisoned")
    }
}

impl Default for TestClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for TestClock {
    fn now(&self) -> Timestamp {
        let mut next_reading = self.lock();
        let now = *next_reading;
        *next_reading = now + TICK;
        now
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_reading_is_one_tick_after_the_last_starting_from_a_set_time() {
        let clock = TestClock::new();
        let set_to: Timestamp = "2027-03-04T05:06:07Z".parse().unwrap();

        clock.set(set_to);

        assert_eq!([clock.now(), clock.now()], [set_to, set_to + TICK]);
    }
}
