use std::fs::{self, File, OpenOptions};
use std::io::{self, IsTerminal};
use std::path::Path;
use std::sync::Mutex;

use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;

const LOG_FILE_NAME: &str = "obelus-app.log";

pub fn install_logger(logs: &Path) {
    match open_log_file(logs) {
        Ok(file) => tracing_subscriber::fmt()
            .with_env_filter(log_filter())
            .with_ansi(false)
            .with_writer(Mutex::new(file))
            .init(),
        Err(error) => {
            install_stderr_logger();
            tracing::warn!(logs = %logs.display(), %error, "cannot open the log file; logging to stderr");
        }
    }
}

pub fn install_stderr_logger() {
    tracing_subscriber::fmt()
        .with_env_filter(log_filter())
        .with_ansi(io::stderr().is_terminal())
        .with_writer(io::stderr)
        .init();
}

fn open_log_file(logs: &Path) -> io::Result<File> {
    fs::create_dir_all(logs)?;
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(logs.join(LOG_FILE_NAME))
}

fn log_filter() -> EnvFilter {
    EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .with_env_var("OBELUS_LOG")
        .from_env_lossy()
}
