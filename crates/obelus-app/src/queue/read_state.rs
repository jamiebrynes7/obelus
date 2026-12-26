use obelus_protocol::SessionSummary;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadState {
    Read,
    Unread,
}

impl ReadState {
    pub fn toggled(self) -> Self {
        match self {
            Self::Read => Self::Unread,
            Self::Unread => Self::Read,
        }
    }

    pub fn of(summary: &SessionSummary) -> Option<Self> {
        if !summary.is_pending() {
            None
        } else if summary.is_read() {
            Some(Self::Read)
        } else {
            Some(Self::Unread)
        }
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::{
        annotate_decision, annotate_filing, decided, read_at, summary,
    };

    use super::*;

    fn pending() -> SessionSummary {
        summary(
            "ob-aaaaa1",
            "2026-11-29T10:00:00Z",
            annotate_filing("Draft the release notes", "/repos/alpha"),
        )
    }

    #[test]
    fn a_pending_case_is_unread_until_it_is_read() {
        assert_eq!(ReadState::of(&pending()), Some(ReadState::Unread));
        assert_eq!(
            ReadState::of(&read_at(pending(), "2026-11-29T11:00:00Z")),
            Some(ReadState::Read)
        );
    }

    #[test]
    fn a_decided_case_has_no_read_state_whether_or_not_it_was_read() {
        let decision = annotate_decision("2026-11-29T12:00:00Z");

        assert_eq!(ReadState::of(&decided(pending(), decision.clone())), None);
        assert_eq!(
            ReadState::of(&decided(
                read_at(pending(), "2026-11-29T11:00:00Z"),
                decision
            )),
            None
        );
    }
}
