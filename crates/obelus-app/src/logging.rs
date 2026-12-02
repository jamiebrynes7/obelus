use std::backtrace::Backtrace;
use std::fs::{self, File, OpenOptions};
use std::io::{self, IsTerminal};
use std::panic::{self, PanicHookInfo};
use std::path::Path;
use std::sync::Mutex;
use std::thread;

use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;

const LOG_FILE_NAME: &str = "obelus-app.log";

pub fn install_logger(logs: &Path) {
    match open_log_file(logs) {
        Ok(file) => {
            tracing_subscriber::fmt()
                .with_env_filter(log_filter())
                .with_ansi(false)
                .with_writer(Mutex::new(file))
                .init();
            install_panic_hook();
            log_start();
        }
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
    install_panic_hook();
    log_start();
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

fn log_start() {
    tracing::info!(
        package_version = env!("CARGO_PKG_VERSION"),
        pid = std::process::id(),
        "starting"
    );
}

fn install_panic_hook() {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        log_panic(info);
        previous(info);
    }));
}

fn log_panic(info: &PanicHookInfo<'_>) {
    let thread = thread::current();
    tracing::error!(
        panic = info.payload_as_str().unwrap_or("<non-string payload>"),
        location = info.location().map(ToString::to_string),
        thread = thread.name().unwrap_or("<unnamed>"),
        backtrace = %Backtrace::force_capture(),
        "panicked"
    );
}

#[cfg(test)]
mod tests {
    use std::io::{self, Write};
    use std::panic;
    use std::sync::{Arc, Mutex};
    use std::thread;

    use super::install_panic_hook;

    #[derive(Clone, Default)]
    struct SharedBuffer(Arc<Mutex<Vec<u8>>>);

    impl SharedBuffer {
        fn contents(&self) -> String {
            String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
        }
    }

    impl Write for SharedBuffer {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_panic_is_logged_with_its_context_before_the_previous_hook_runs() {
        let buffer = SharedBuffer::default();
        let original_hook = panic::take_hook();
        let recorder = buffer.clone();
        panic::set_hook(Box::new(move |_| {
            recorder.clone().write_all(b"previous hook ran\n").unwrap();
        }));
        install_panic_hook();
        let writer = buffer.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();

        let outcome = thread::Builder::new()
            .name("panic-probe".into())
            .spawn(|| {
                tracing::subscriber::with_default(subscriber, || {
                    panic::catch_unwind(|| panic!("the probe gave up"))
                })
            })
            .unwrap()
            .join()
            .unwrap();
        panic::set_hook(original_hook);

        assert!(outcome.is_err());
        let log = buffer.contents();
        assert!(log.contains("ERROR"), "{log}");
        assert!(log.contains("panic=\"the probe gave up\""), "{log}");
        assert!(log.contains(file!()), "{log}");
        assert!(log.contains("thread=\"panic-probe\""), "{log}");
        assert!(log.contains("backtrace="), "{log}");
        let logged_at = log.find("panicked").expect(&log);
        let previous_hook_ran_at = log.find("previous hook ran").expect(&log);
        assert!(logged_at < previous_hook_ran_at, "{log}");
    }
}
