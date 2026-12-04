use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::PathBuf;

use obelus_protocol::Home;

const LOCK_FILE_NAME: &str = "obelusd.lock";

#[derive(Debug)]
pub struct Instance {
    home: Home,
    locked_file: File,
}

#[derive(Debug)]
pub enum ClaimError {
    HeldElsewhere,
    Io { path: PathBuf, source: io::Error },
}

impl Instance {
    pub fn claim(home: &Home) -> Result<Self, ClaimError> {
        let path = home.root().join(LOCK_FILE_NAME);
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path);
        let file = match file {
            Ok(file) => file,
            Err(source) => return Err(ClaimError::Io { path, source }),
        };
        match file.try_lock() {
            Ok(()) => Ok(Self {
                home: home.clone(),
                locked_file: file,
            }),
            Err(TryLockError::WouldBlock) => Err(ClaimError::HeldElsewhere),
            Err(TryLockError::Error(source)) => Err(ClaimError::Io { path, source }),
        }
    }

    pub fn home(&self) -> &Home {
        &self.home
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        if let Err(error) = self.locked_file.unlock() {
            tracing::warn!(%error, "failed to release the instance lock");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_claim_fails_while_the_first_is_held() {
        let root = tempfile::tempdir().unwrap();
        let home = Home::new(root.path());
        let _first = Instance::claim(&home).unwrap();

        assert!(matches!(
            Instance::claim(&home),
            Err(ClaimError::HeldElsewhere)
        ));
    }

    #[test]
    fn the_claim_is_released_when_dropped_even_while_a_duplicate_descriptor_survives() {
        let root = tempfile::tempdir().unwrap();
        let home = Home::new(root.path());
        let instance = Instance::claim(&home).unwrap();
        let surviving_duplicate = instance.locked_file.try_clone().unwrap();

        drop(instance);

        assert!(Instance::claim(&home).is_ok());
        drop(surviving_duplicate);
    }

    #[test]
    fn the_instance_names_the_home_it_was_claimed_on() {
        let root = tempfile::tempdir().unwrap();
        let home = Home::new(root.path());
        let instance = Instance::claim(&home).unwrap();

        assert_eq!(instance.home(), &home);
    }

    #[test]
    fn the_claim_is_released_when_dropped() {
        let root = tempfile::tempdir().unwrap();
        let home = Home::new(root.path());
        drop(Instance::claim(&home).unwrap());

        assert!(Instance::claim(&home).is_ok());
    }
}
