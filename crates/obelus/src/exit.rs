use std::process::{ExitCode, Termination};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Success,
    Usage,
    Daemon,
    TimedOut,
}

impl Exit {
    fn code(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::Usage => 1,
            Self::Daemon => 2,
            Self::TimedOut => 3,
        }
    }
}

impl Termination for Exit {
    fn report(self) -> ExitCode {
        ExitCode::from(self.code())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec_code(exit: Exit) -> u8 {
        match exit {
            Exit::Success => 0,
            Exit::Usage => 1,
            Exit::Daemon => 2,
            Exit::TimedOut => 3,
        }
    }

    #[test]
    fn exits_map_to_the_codes_the_spec_assigns() {
        for exit in [Exit::Success, Exit::Usage, Exit::Daemon, Exit::TimedOut] {
            assert_eq!(exit.code(), spec_code(exit), "{exit:?}");
        }
    }
}
