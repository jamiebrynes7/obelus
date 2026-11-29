use std::process::ExitCode;

use obelus_protocol::Home;
use obelusd::Daemon;

#[tokio::main]
async fn main() -> ExitCode {
    let home = match Home::from_env() {
        Ok(home) => home,
        Err(error) => {
            eprintln!("obelusd: {error}");
            return ExitCode::FAILURE;
        }
    };
    let daemon = match Daemon::start(&home) {
        Ok(daemon) => daemon,
        Err(error) => {
            eprintln!("obelusd: {error}");
            return ExitCode::FAILURE;
        }
    };
    eprintln!("obelusd: listening on {}", home.socket().display());
    match daemon.serve().await {}
}
