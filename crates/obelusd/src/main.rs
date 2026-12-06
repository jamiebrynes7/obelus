use std::process::ExitCode;
use std::sync::Arc;

use obelus_protocol::{Home, user_home};
use obelusd::{
    Config, Daemon, NotificationCenterNotifier, Notifier, SilentNotifier, StartError, SystemClock,
};

mod logging;

#[tokio::main]
async fn main() -> ExitCode {
    logging::install_logger();
    let config = match Home::from_env() {
        Ok(home) => Config::new(home),
        Err(error) => {
            tracing::error!(%error, "cannot start obelusd");
            return ExitCode::FAILURE;
        }
    };
    let daemon = match Daemon::start(&config, Arc::new(SystemClock), notifier()) {
        Ok(daemon) => daemon,
        Err(error @ StartError::AlreadyRunning { .. }) => {
            tracing::info!(%error, "leaving the home to the running obelusd");
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            tracing::error!(%error, "cannot start obelusd");
            return ExitCode::FAILURE;
        }
    };
    tracing::info!(socket = %config.home.socket().display(), "listening");
    match daemon.serve().await {}
}

fn notifier() -> Arc<dyn Notifier> {
    match NotificationCenterNotifier::for_main_bundle(user_home()) {
        Some(notifier) => Arc::new(notifier),
        None => {
            tracing::warn!(
                "not running inside an app bundle, so filed sessions post no notifications"
            );
            Arc::new(SilentNotifier)
        }
    }
}
