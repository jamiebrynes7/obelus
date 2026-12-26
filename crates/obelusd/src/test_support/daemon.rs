use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use obelus_protocol::{Decision, Home, SessionId, SessionMetadata};
use tempfile::TempDir;
use tokio::runtime::Runtime;

use super::{RecordingNotifier, TestClock};
use crate::store::session_dir::SessionDir;
use crate::{Config, Daemon};

pub struct TestDaemon {
    running_dropped_before_root: Option<Runtime>,
    root: TempDir,
    clock: Arc<TestClock>,
    notifier: Arc<RecordingNotifier>,
    prune_every: Option<Duration>,
}

impl TestDaemon {
    pub fn start() -> Self {
        Self::start_with(None)
    }

    pub fn start_pruning_every(every: Duration) -> Self {
        Self::start_with(Some(every))
    }

    fn start_with(prune_every: Option<Duration>) -> Self {
        let root = tempfile::tempdir().expect("create a temporary obelus home");
        let mut daemon = Self {
            running_dropped_before_root: None,
            root,
            clock: Arc::new(TestClock::new()),
            notifier: Arc::new(RecordingNotifier::default()),
            prune_every,
        };
        daemon.restart();
        daemon
    }

    pub fn stop(&mut self) {
        self.running_dropped_before_root = None;
    }

    pub fn restart(&mut self) {
        self.stop();
        self.running_dropped_before_root = Some(self.serve());
    }

    pub fn clock(&self) -> &TestClock {
        &self.clock
    }

    pub fn notifier(&self) -> &RecordingNotifier {
        &self.notifier
    }

    pub fn root(&self) -> &Path {
        self.root.path()
    }

    pub fn home(&self) -> Home {
        Home::new(self.root())
    }

    pub fn session_dir(&self, id: &SessionId) -> PathBuf {
        SessionDir::of(self.root(), id).path().to_path_buf()
    }

    pub fn sessions_dir(&self) -> PathBuf {
        SessionDir::sessions_dir(self.root())
    }

    pub fn stored_session_metadata(&self, id: &SessionId) -> SessionMetadata {
        SessionDir::of(self.root(), id)
            .read_recorded_session(id)
            .expect("read a stored session record")
            .metadata
    }

    pub fn stored_decision(&self, id: &SessionId) -> Decision {
        SessionDir::of(self.root(), id)
            .read_decision()
            .expect("read a stored decision record")
            .unwrap_or_else(|| panic!("{id} is not decided"))
    }

    pub fn session_dir_names(&self) -> Vec<String> {
        fs::read_dir(self.sessions_dir())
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

    fn serve(&self) -> Runtime {
        let runtime = Runtime::new().expect("build a tokio runtime");
        let mut config = Config::new(self.home());
        if let Some(every) = self.prune_every {
            config.prune_every = every;
        }
        let daemon = {
            let _context = runtime.enter();
            Daemon::start(
                &config,
                Arc::clone(&self.clock) as _,
                Arc::clone(&self.notifier) as _,
            )
            .expect("start obelusd")
        };
        runtime.spawn(daemon.serve());
        runtime
    }
}
