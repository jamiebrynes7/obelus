use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Context as _;
use gpui_kit::component::ThemeMode;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, App, HeadlessAppContext, PlatformTextSystem, Window};
use obelus_app::{AppAssets, Config};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::{
    AttachmentData, AttachmentDeclaration, AttachmentKind, Filing, NewSession, Ruling, SessionId,
};
use obelusd::test_support::TestDaemon;

const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);
pub const USER_HOME: &str = "/Users/reviewer";

pub struct Harness {
    cx: HeadlessAppContext,
    window: AnyWindowHandle,
    daemon: TestDaemon,
}

impl Harness {
    pub fn start(
        text_system: Arc<dyn PlatformTextSystem>,
        appearance: ThemeMode,
    ) -> anyhow::Result<Self> {
        let daemon = TestDaemon::start();
        let settings = serde_json::json!({ "appearance": appearance });
        std::fs::write(daemon.home().config_file(), settings.to_string())
            .context("failed to configure the scenario's appearance")?;
        let mut cx = HeadlessAppContext::with_platform(
            text_system,
            Arc::new(AppAssets),
            gpui_platform::current_headless_renderer,
        );
        cx.allow_parking();
        let config = Config {
            home: daemon.home(),
            user_home: Some(USER_HOME.into()),
            reconnect_interval: RECONNECT_INTERVAL,
        };
        let opening = cx
            .update(|cx| obelus_app::start(&config, cx))
            .context("failed to start the app")?;
        let window = cx
            .foreground_executor()
            .block_test(opening)
            .context("failed to open the queue window")?;
        Ok(Self { cx, window, daemon })
    }

    pub fn file(&self, session: NewSession) -> anyhow::Result<SessionId> {
        Client::connect_with_options(ConnectOptions::default().socket(self.daemon.home().socket()))
            .and_then(|mut client| client.create(session))
            .context("failed to file a session into the scenario daemon")
    }

    pub fn file_doc_with_images(
        &self,
        filing: Filing,
        doc: &str,
        images: &[(&str, &[u8])],
    ) -> anyhow::Result<SessionId> {
        let session = NewSession {
            filing,
            snapshot: doc.to_owned(),
            description: None,
            attachments: images
                .iter()
                .map(|(name, _)| AttachmentDeclaration {
                    name: (*name).to_owned(),
                    kind: AttachmentKind::Image,
                })
                .collect(),
        };
        let mut client = Client::connect_with_options(
            ConnectOptions::default().socket(self.daemon.home().socket()),
        )?;
        let id = client.create(session)?;
        for (name, bytes) in images {
            client.attach(
                id.clone(),
                (*name).to_owned(),
                AttachmentData::new(bytes.to_vec()),
            )?;
        }
        if !images.is_empty() {
            client.commit(id.clone())?;
        }
        Ok(id)
    }

    pub fn decide(&self, id: &SessionId, ruling: Ruling) -> anyhow::Result<()> {
        Client::connect_with_options(ConnectOptions::default().socket(self.daemon.home().socket()))
            .and_then(|mut client| client.decide(id.clone(), ruling))
            .map(drop)
            .context("failed to decide a session in the scenario daemon")
    }

    pub fn stop_daemon(&mut self) {
        self.daemon.stop();
    }

    pub fn advance_clock(&mut self, by: Duration) {
        self.cx.advance_clock(by);
    }

    pub fn update_window<R>(
        &mut self,
        update: impl FnOnce(&mut Window, &mut App) -> R,
    ) -> anyhow::Result<R> {
        self.cx
            .update_window(self.window, |_, window, cx| update(window, cx))
    }

    pub fn wait_until(
        &mut self,
        what: &str,
        mut condition: impl FnMut(&mut Window, &mut App) -> bool,
    ) -> anyhow::Result<()> {
        let give_up_at = Instant::now() + UI_DEADLINE;
        loop {
            self.cx.run_until_parked();
            let met = self.update_window(|window, cx| {
                window.render_frame(cx);
                condition(window, cx)
            })?;
            if met {
                return Ok(());
            }
            anyhow::ensure!(
                Instant::now() < give_up_at,
                "timed out waiting until {what}"
            );
            thread::sleep(UI_POLL);
        }
    }

    pub fn capture_last_frame(mut self, png: &Path) -> anyhow::Result<()> {
        if std::env::var_os("OBELUS_PAINTED_ROWS").is_some() {
            self.update_window(|_, cx| obelus_diff::RowDrawing::Painted.apply(cx))?;
            for _ in 0..3 {
                self.cx.run_until_parked();
                self.update_window(|window, cx| window.render_frame(cx))?;
            }
        }
        self.cx
            .capture_screenshot(self.window)?
            .save(png)
            .with_context(|| format!("failed to write {}", png.display()))
    }
}
