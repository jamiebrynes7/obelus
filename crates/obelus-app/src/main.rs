mod logging;

use std::process::ExitCode;

use obelus_app::{AppAssets, Config};
use obelus_protocol::{Home, user_home};

fn main() -> ExitCode {
    let config = match Home::from_env() {
        Ok(home) => Config {
            user_home: user_home(),
            ..Config::new(home)
        },
        Err(error) => {
            logging::install_stderr_logger();
            tracing::error!(%error, "cannot start obelus-app");
            return ExitCode::FAILURE;
        }
    };
    logging::install_logger(config.home.logs());
    let application = gpui_kit::application().with_assets(AppAssets);
    application.on_reopen(|cx| {
        if let Err(error) = obelus_app::show_queue_window(cx) {
            tracing::error!(%error, "failed to reopen the queue window");
        }
    });
    application.run(move |cx| {
        if let Err(error) = obelus_app::start(&config, cx) {
            tracing::error!(%error, "failed to open the queue window");
            cx.quit();
            return;
        }
        if let Err(error) = obelus_app::follow_pending_count_in_dock(cx) {
            tracing::error!(%error, "failed to follow the pending count in the dock");
        }
    });
    ExitCode::SUCCESS
}
