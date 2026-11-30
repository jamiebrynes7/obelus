use std::process::ExitCode;
use std::sync::Arc;

use obelus_protocol::Home;
use obelusd::{Config, Daemon, SilentNotifier, SystemClock};

#[tokio::main]
async fn main() -> ExitCode {
    let config = match Home::from_env() {
        Ok(home) => Config::new(home),
        Err(error) => {
            eprintln!("obelusd: {error}");
            return ExitCode::FAILURE;
        }
    };
    let daemon = match Daemon::start(&config, Arc::new(SystemClock), Arc::new(SilentNotifier)) {
        Ok(daemon) => daemon,
        Err(error) => {
            eprintln!("obelusd: {error}");
            return ExitCode::FAILURE;
        }
    };
    eprintln!("obelusd: listening on {}", config.home.socket().display());
    match daemon.serve().await {}
}
