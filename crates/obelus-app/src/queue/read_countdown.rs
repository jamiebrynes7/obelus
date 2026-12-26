use std::mem;
use std::time::Duration;

use obelus_protocol::SessionId;

use crate::queue::read_state::ReadState;

pub const READ_AFTER: Duration = Duration::from_secs(2);

#[derive(Default)]
pub enum ReadCountdown<Countdown> {
    #[default]
    Stopped,
    Undetermined(SessionId),
    Waiting(SessionId),
    Running {
        id: SessionId,
        _countdown: Countdown,
    },
}

impl<Countdown> ReadCountdown<Countdown> {
    pub fn opened(&mut self, id: SessionId) {
        *self = Self::Undetermined(id);
    }

    pub fn undetermined(&self) -> Option<&SessionId> {
        match self {
            Self::Undetermined(id) => Some(id),
            Self::Stopped | Self::Waiting(_) | Self::Running { .. } => None,
        }
    }

    pub fn determined(&mut self, state: Option<ReadState>) {
        let Self::Undetermined(id) = self else {
            return;
        };
        *self = match state {
            Some(ReadState::Unread) => Self::Waiting(id.clone()),
            Some(ReadState::Read) | None => Self::Stopped,
        };
    }

    pub fn stop(&mut self) {
        *self = Self::Stopped;
    }

    pub fn stop_for(&mut self, id: &SessionId) {
        if self.unmarked_opening() == Some(id) {
            self.stop();
        }
    }

    pub fn rewind(&mut self) {
        if let Self::Running { id, .. } = mem::take(self) {
            *self = Self::Waiting(id);
        }
    }

    pub fn waiting_to_run(&self) -> Option<&SessionId> {
        match self {
            Self::Waiting(id) => Some(id),
            Self::Stopped | Self::Undetermined(_) | Self::Running { .. } => None,
        }
    }

    pub fn run(&mut self, countdown: Countdown) {
        if let Self::Waiting(id) = mem::take(self) {
            *self = Self::Running {
                id,
                _countdown: countdown,
            };
        }
    }

    #[must_use = "an elapsed countdown is what marks the session read"]
    pub fn elapse(&mut self, id: &SessionId) -> bool {
        let running_for_this_opening =
            matches!(self, Self::Running { id: running, .. } if running == id);
        if running_for_this_opening {
            self.stop();
        }
        running_for_this_opening
    }

    fn unmarked_opening(&self) -> Option<&SessionId> {
        match self {
            Self::Stopped => None,
            Self::Undetermined(id) | Self::Waiting(id) | Self::Running { id, .. } => Some(id),
        }
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::session_id;

    use super::*;

    #[test]
    fn an_unread_opening_waits_to_run_until_it_runs() {
        let mut countdown = ReadCountdown::<()>::default();
        let id = session_id("ob-aaaaa1");

        countdown.opened(id.clone());
        countdown.determined(Some(ReadState::Unread));
        let waiting = countdown.waiting_to_run().cloned();
        countdown.run(());

        assert_eq!(waiting, Some(id));
        assert_eq!(countdown.waiting_to_run(), None);
    }

    #[test]
    fn a_running_countdown_elapses_once_for_its_own_session() {
        let mut countdown = ReadCountdown::<()>::default();
        let id = session_id("ob-aaaaa1");
        countdown.opened(id.clone());
        countdown.determined(Some(ReadState::Unread));
        countdown.run(());

        let other = countdown.elapse(&session_id("ob-bbbbb1"));
        let first = countdown.elapse(&id);
        let second = countdown.elapse(&id);

        assert!(!other);
        assert!(first);
        assert!(!second);
        assert_eq!(countdown.waiting_to_run(), None);
    }

    #[test]
    fn a_rewound_countdown_waits_to_run_again_and_does_not_elapse() {
        let mut countdown = ReadCountdown::<()>::default();
        let id = session_id("ob-aaaaa1");
        countdown.opened(id.clone());
        countdown.determined(Some(ReadState::Unread));
        countdown.run(());

        countdown.rewind();

        assert!(!countdown.elapse(&id));
        assert_eq!(countdown.waiting_to_run(), Some(&id));
    }

    #[test]
    fn stopping_for_the_open_session_ends_its_opening_and_leaves_others_alone() {
        let mut countdown = ReadCountdown::<()>::default();
        let id = session_id("ob-aaaaa1");
        countdown.opened(id.clone());
        countdown.determined(Some(ReadState::Unread));

        countdown.stop_for(&session_id("ob-bbbbb1"));
        let after_other = countdown.waiting_to_run().cloned();
        countdown.stop_for(&id);

        assert_eq!(after_other, Some(id));
        assert_eq!(countdown.waiting_to_run(), None);
    }

    #[test]
    fn a_stopped_countdown_does_not_start_running() {
        let mut countdown = ReadCountdown::<()>::default();

        countdown.run(());

        assert!(!countdown.elapse(&session_id("ob-aaaaa1")));
    }

    #[test]
    fn an_opening_with_no_read_state_never_waits_to_run() {
        let mut countdown = ReadCountdown::<()>::default();

        countdown.opened(session_id("ob-aaaaa1"));
        countdown.determined(None);

        assert_eq!(countdown.waiting_to_run(), None);
    }

    #[test]
    fn a_read_opening_never_waits_to_run() {
        let mut countdown = ReadCountdown::<()>::default();

        countdown.opened(session_id("ob-aaaaa1"));
        countdown.determined(Some(ReadState::Read));

        assert_eq!(countdown.waiting_to_run(), None);
    }

    #[test]
    fn an_undetermined_opening_waits_to_run_only_once_determined_unread() {
        let mut countdown = ReadCountdown::<()>::default();
        let id = session_id("ob-aaaaa1");

        countdown.opened(id.clone());
        let before = countdown.waiting_to_run().cloned();
        countdown.determined(Some(ReadState::Unread));

        assert_eq!(before, None);
        assert_eq!(countdown.waiting_to_run(), Some(&id));
    }

    #[test]
    fn only_an_undetermined_opening_is_determined() {
        let mut countdown = ReadCountdown::<()>::default();
        let id = session_id("ob-aaaaa1");
        countdown.opened(id.clone());
        countdown.determined(Some(ReadState::Unread));

        countdown.determined(Some(ReadState::Read));

        assert_eq!(countdown.waiting_to_run(), Some(&id));
    }
}
