use std::any::Any;
use std::mem;
use std::panic::{self, AssertUnwindSafe};
use std::process::{self, ExitCode};
use std::sync::Arc;
use std::thread;

use obelus_protocol::{Home, user_home};
use obelusd::{
    ClickRouting, Config, Daemon, NotificationCenter, Notifier, SilentNotifier, StartError,
    SystemClock, WorkspaceSessionOpener,
};
use tokio::runtime::Runtime;

mod logging;

unsafe extern "C" {
    fn dispatch_main() -> !;
}

fn main() -> ExitCode {
    logging::install_logger();
    let config = match Home::from_env() {
        Ok(home) => Config::new(home),
        Err(error) => {
            tracing::error!(%error, "cannot start obelusd");
            return ExitCode::FAILURE;
        }
    };
    let runtime = match Runtime::new() {
        Ok(runtime) => runtime,
        Err(error) => {
            tracing::error!(%error, "cannot start obelusd: failed to build the tokio runtime");
            return ExitCode::FAILURE;
        }
    };
    let notification_center = NotificationCenter::for_main_bundle(user_home()).map(Arc::new);
    let started = {
        let _context = runtime.enter();
        Daemon::start(
            &config,
            Arc::new(SystemClock),
            notifier(notification_center.as_ref()),
        )
    };
    let daemon = match started {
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
    let click_routing = notification_center.as_deref().map(route_clicks);
    if let Err(error) = thread::Builder::new()
        .name("serve".into())
        .spawn(move || serve_or_exit(&runtime, daemon))
    {
        tracing::error!(%error, "cannot start obelusd: failed to spawn the server thread");
        return ExitCode::FAILURE;
    }
    tracing::info!(socket = %config.home.socket().display(), "listening");
    mem::forget(click_routing);
    drop((config, notification_center));
    unsafe { dispatch_main() }
}

fn notifier(notification_center: Option<&Arc<NotificationCenter>>) -> Arc<dyn Notifier> {
    match notification_center {
        Some(center) => Arc::clone(center) as _,
        None => {
            tracing::warn!(
                "not running inside an app bundle, so filed sessions post no notifications"
            );
            Arc::new(SilentNotifier)
        }
    }
}

fn route_clicks(notification_center: &NotificationCenter) -> ClickRouting {
    notification_center.withdraw_all_delivered();
    notification_center.route_clicks_to(Arc::new(WorkspaceSessionOpener))
}

fn serve_or_exit(runtime: &Runtime, daemon: Daemon) {
    let Err(panic) = panic::catch_unwind(AssertUnwindSafe(|| runtime.block_on(daemon.serve())));
    tracing::error!(
        panic = panic_message(panic.as_ref()),
        "the socket server panicked, so obelusd exits"
    );
    process::exit(1);
}

fn panic_message(panic: &(dyn Any + Send)) -> &str {
    panic
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| panic.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("a panic without a message")
}
