use std::fs;
use std::path::{Path, PathBuf};

use obelus_protocol::{Home, SessionId};
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::Daemon;
use crate::store::{session_dir, sessions_dir};

pub struct TestDaemon {
    _runtime_dropped_before_root: Runtime,
    root: TempDir,
}

impl TestDaemon {
    pub fn start() -> Self {
        let root = tempfile::tempdir().expect("create a temporary obelus home");
        let runtime = Runtime::new().expect("build a tokio runtime");
        let daemon = {
            let _context = runtime.enter();
            Daemon::start(&Home::new(root.path())).expect("start obelusd")
        };
        runtime.spawn(daemon.serve());
        Self {
            _runtime_dropped_before_root: runtime,
            root,
        }
    }

    pub fn root(&self) -> &Path {
        self.root.path()
    }

    pub fn home(&self) -> Home {
        Home::new(self.root())
    }

    pub fn session_dir(&self, id: &SessionId) -> PathBuf {
        session_dir(self.root(), id)
    }

    pub fn session_dir_names(&self) -> Vec<String> {
        fs::read_dir(sessions_dir(self.root()))
            .expect("read the sessions directory")
            .map(|entry| {
                entry
                    .expect("read a sessions directory entry")
                    .file_name()
                    .into_string()
                    .expect("session directory names are UTF-8")
            })
            .collect()
    }
}
