mod logging;

use std::process::ExitCode;

use obelus_app::Config;
use obelus_protocol::Home;

fn main() -> ExitCode {
    let config = match Home::from_env() {
        Ok(home) => Config::new(home),
        Err(error) => {
            logging::install_stderr_logger();
            tracing::error!(%error, "cannot start obelus-app");
            return ExitCode::FAILURE;
        }
    };
    logging::install_logger(config.home.logs());
    let application = gpui_kit::application();
    application.on_reopen(|cx| {
        if let Err(error) = obelus_app::show_queue_window(cx) {
            tracing::error!(%error, "failed to reopen the queue window");
        }
    });
    application.run(move |cx| {
        if let Err(error) = obelus_app::start(&config, cx) {
            tracing::error!(%error, "failed to open the queue window");
            cx.quit();
        }
    });
    ExitCode::SUCCESS
}
