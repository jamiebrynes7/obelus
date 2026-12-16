mod logging;

use std::process::ExitCode;

use futures::StreamExt;
use futures::channel::mpsc::{self, UnboundedReceiver};
use gpui_kit::{App, AsyncApp};
use obelus_app::{AppAssets, Config};
use obelus_protocol::{Home, user_home};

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
    let config = Config {
        user_home: user_home(),
        ..Config::new(home)
    };
    let application = gpui_kit::application().with_assets(AppAssets);
    application.on_reopen(|cx| {
        let reopening = obelus_app::show_queue_window(cx);
        cx.spawn(async move |_| {
            if let Err(error) = reopening.await {
                tracing::error!(%error, "failed to reopen the queue window");
            }
        })
        .detach();
    });
    let (opened_urls, urls_to_open) = mpsc::unbounded();
    application.on_open_urls(move |urls| {
        let _ignored_once_the_app_has_quit = opened_urls.unbounded_send(urls);
    });
    application.run(move |cx| {
        let opening = match obelus_app::start(&config, cx) {
            Ok(opening) => opening,
            Err(error) => {
                tracing::error!(%error, "failed to start the app");
                cx.quit();
                return;
            }
        };
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                tracing::error!(%error, "failed to open the queue window");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        if let Err(error) = obelus_app::follow_pending_count_in_dock(cx) {
            tracing::error!(%error, "failed to follow the pending count in the dock");
        }
        cx.spawn(async move |cx| open_urls_as_they_arrive(urls_to_open, cx).await)
            .detach();
    });
    ExitCode::SUCCESS
}

async fn open_urls_as_they_arrive(
    mut urls_to_open: UnboundedReceiver<Vec<String>>,
    cx: &mut AsyncApp,
) {
    while let Some(urls) = urls_to_open.next().await {
        cx.update(|cx| urls.iter().for_each(|url| open_url(url, cx)));
    }
}

fn open_url(url: &str, cx: &mut App) {
    let opening = match obelus_app::open_session_url(url, cx) {
        Ok(opening) => opening,
        Err(error) => {
            tracing::warn!(url, %error, "failed to open a url");
            return;
        }
    };
    let url = url.to_owned();
    cx.spawn(async move |_| {
        if let Err(error) = opening.await {
            tracing::warn!(url, %error, "failed to open a url");
        }
    })
    .detach();
}
