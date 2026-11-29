use std::process::ExitCode;
use std::time::Duration;

use obelus_protocol::Home;

const RECONNECT_INTERVAL: Duration = Duration::from_secs(2);

fn main() -> ExitCode {
    let home = match Home::from_env() {
        Ok(home) => home,
        Err(error) => {
            eprintln!("obelus-app: {error}");
            return ExitCode::FAILURE;
        }
    };
    let application = gpui_kit::application();
    application.on_reopen(|cx| {
        if let Err(error) = obelus_app::show_queue_window(cx) {
            eprintln!("obelus-app: failed to reopen the queue window: {error}");
        }
    });
    application.run(move |cx| {
        if let Err(error) = obelus_app::start(home.socket(), RECONNECT_INTERVAL, cx) {
            eprintln!("obelus-app: failed to open the queue window: {error}");
            cx.quit();
        }
    });
    ExitCode::SUCCESS
}
