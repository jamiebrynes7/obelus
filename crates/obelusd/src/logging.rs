use std::backtrace::Backtrace;
use std::io::{self, IsTerminal};
use std::panic::{self, PanicHookInfo};
use std::thread;

use obelusd::log_subscriber;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::util::SubscriberInitExt;

pub fn install_logger() {
    log_subscriber(log_filter(), io::stderr().is_terminal(), io::stderr).init();
    install_panic_hook();
    log_start();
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
    use std::io::Write;
    use std::panic;
    use std::thread;

    use obelusd::test_support::CapturedLog;

    use super::install_panic_hook;

    #[test]
    fn a_panic_is_logged_with_its_context_before_the_previous_hook_runs() {
        let log = CapturedLog::default();
        let original_hook = panic::take_hook();
        let recorder = log.clone();
        panic::set_hook(Box::new(move |_| {
            recorder.clone().write_all(b"previous hook ran\n").unwrap();
        }));
        install_panic_hook();
        let subscriber = log.subscriber();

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
        let log = log.contents();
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
