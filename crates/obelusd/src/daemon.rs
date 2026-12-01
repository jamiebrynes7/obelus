use std::convert::Infallible;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::net::UnixListener;

use crate::clock::Clock;
use crate::config::Config;
use crate::connection;
use crate::instance_lock::{AcquireError, InstanceLock};
use crate::notifier::Notifier;
use crate::owner_only_dir::create_owner_only_dir;
use crate::queue::Queue;
use crate::store::Store;

const ACCEPT_RETRY_DELAY: Duration = Duration::from_millis(100);

pub struct Daemon {
    _instance: InstanceLock,
    listener: UnixListener,
    queue: Arc<Queue>,
}

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("failed to create {}: {source}", root.display())]
    CreateRoot {
        root: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to lock {}: {source}", path.display())]
    Lock {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to open the store at {}: {source}", root.display())]
    OpenStore {
        root: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("obelusd is already running on {}", socket.display())]
    AlreadyRunning { socket: PathBuf },
    #[error("failed to listen on {}: {source}", socket.display())]
    Bind {
        socket: PathBuf,
        #[source]
        source: io::Error,
    },
}

impl Daemon {
    pub fn start(
        config: &Config,
        clock: Arc<dyn Clock>,
        notifier: Arc<dyn Notifier>,
    ) -> Result<Self, StartError> {
        let home = &config.home;
        create_owner_only_dir(home.root()).map_err(|source| StartError::CreateRoot {
            root: home.root().to_path_buf(),
            source,
        })?;
        let instance = InstanceLock::acquire(home.root()).map_err(|error| match error {
            AcquireError::HeldElsewhere => StartError::AlreadyRunning {
                socket: home.socket(),
            },
            AcquireError::Io { path, source } => StartError::Lock { path, source },
        })?;
        let store =
            Store::open(home.root(), &instance).map_err(|source| StartError::OpenStore {
                root: home.root().to_path_buf(),
                source,
            })?;
        let queue = Arc::new(Queue::new(store, clock));
        notifier.subscribe_to(queue.events());
        let listener = replace_stale_socket_and_bind(&instance, home.socket())?;
        Ok(Self {
            _instance: instance,
            listener,
            queue,
        })
    }

    pub async fn serve(self) -> Infallible {
        loop {
            match self.listener.accept().await {
                Ok((stream, _)) => {
                    let queue = Arc::clone(&self.queue);
                    tokio::spawn(async move {
                        if let Err(error) = connection::serve(stream, queue).await {
                            tracing::warn!(%error, "connection failed");
                        }
                    });
                }
                Err(error) => {
                    tracing::error!(%error, "failed to accept a connection");
                    tokio::time::sleep(ACCEPT_RETRY_DELAY).await;
                }
            }
        }
    }
}

fn replace_stale_socket_and_bind(
    _held: &InstanceLock,
    socket: PathBuf,
) -> Result<UnixListener, StartError> {
    match std::fs::remove_file(&socket) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(source) => return Err(StartError::Bind { socket, source }),
    }
    UnixListener::bind(&socket).map_err(|source| StartError::Bind { socket, source })
}

#[cfg(test)]
mod tests {
    use obelus_protocol::Home;

    use super::*;
    use crate::clock::SystemClock;
    use crate::notifier::SilentNotifier;

    #[test]
    fn refuses_to_start_while_another_instance_holds_the_lock_before_binding() {
        let home_dir = tempfile::tempdir().unwrap();
        let home = Home::new(home_dir.path());
        let _other_instance = InstanceLock::acquire(home.root()).unwrap();
        drop(std::os::unix::net::UnixListener::bind(home.socket()).unwrap());
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let _context = runtime.enter();

        let started = Daemon::start(
            &Config::new(home.clone()),
            Arc::new(SystemClock),
            Arc::new(SilentNotifier),
        );

        assert!(matches!(started, Err(StartError::AlreadyRunning { .. })));
        assert!(home.socket().exists());
    }
}
