use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

const LOCK_FILE_NAME: &str = "obelusd.lock";

#[derive(Debug)]
pub struct InstanceLock {
    _held: File,
}

#[derive(Debug)]
pub enum AcquireError {
    HeldElsewhere,
    Io { path: PathBuf, source: io::Error },
}

impl InstanceLock {
    pub fn acquire(root: &Path) -> Result<Self, AcquireError> {
        let path = root.join(LOCK_FILE_NAME);
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path);
        let file = match file {
            Ok(file) => file,
            Err(source) => return Err(AcquireError::Io { path, source }),
        };
        match file.try_lock() {
            Ok(()) => Ok(Self { _held: file }),
            Err(TryLockError::WouldBlock) => Err(AcquireError::HeldElsewhere),
            Err(TryLockError::Error(source)) => Err(AcquireError::Io { path, source }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_acquire_fails_while_the_first_is_held() {
        let root = tempfile::tempdir().unwrap();
        let _first = InstanceLock::acquire(root.path()).unwrap();

        assert!(matches!(
            InstanceLock::acquire(root.path()),
            Err(AcquireError::HeldElsewhere)
        ));
    }

    #[test]
    fn the_lock_is_released_when_dropped() {
        let root = tempfile::tempdir().unwrap();
        drop(InstanceLock::acquire(root.path()).unwrap());

        assert!(InstanceLock::acquire(root.path()).is_ok());
    }
}
