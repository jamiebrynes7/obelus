use std::process::{ExitCode, Termination};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Exit {
    Success = 0,
    Local = 1,
    Daemon = 2,
    TimedOut = 3,
}

impl Termination for Exit {
    fn report(self) -> ExitCode {
        ExitCode::from(self as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exits_map_to_the_codes_the_spec_assigns() {
        assert_eq!(Exit::Success as u8, 0);
        assert_eq!(Exit::Local as u8, 1);
        assert_eq!(Exit::Daemon as u8, 2);
        assert_eq!(Exit::TimedOut as u8, 3);
    }
}
