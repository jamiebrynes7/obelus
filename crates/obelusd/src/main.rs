use std::process::ExitCode;
use std::sync::Arc;

use obelus_protocol::Home;
use obelusd::{Config, Daemon, SilentNotifier, StartError, SystemClock};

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
    let daemon = match Daemon::start(&config, Arc::new(SystemClock), Arc::new(SilentNotifier)) {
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
