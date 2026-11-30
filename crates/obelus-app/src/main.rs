mod logging;

use std::process::ExitCode;
use std::time::Duration;

use obelus_protocol::Home;

const RECONNECT_INTERVAL: Duration = Duration::from_secs(2);

fn main() -> ExitCode {
    let home = match Home::from_env() {
        Ok(home) => home,
        Err(error) => {
            logging::install_stderr_logger();
            tracing::error!(%error, "cannot start obelus-app");
            return ExitCode::FAILURE;
        }
    };
    logging::install_logger(home.logs());
    let application = gpui_kit::application();
    application.on_reopen(|cx| {
        if let Err(error) = obelus_app::show_queue_window(cx) {
            tracing::error!(%error, "failed to reopen the queue window");
        }
    });
    application.run(move |cx| {
        if let Err(error) = obelus_app::start(home.socket(), RECONNECT_INTERVAL, cx) {
            tracing::error!(%error, "failed to open the queue window");
            cx.quit();
        }
    });
    ExitCode::SUCCESS
}
