mod app;
mod app_menu;
mod appearance;
mod assets;
mod config;
mod content;
mod daemon;
mod dock;
mod json_file;
mod queue;
mod settings;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
mod theme;
mod ui;

pub use app::{follow_pending_count_in_dock, open_session_url, show_queue_window, start};
pub use assets::AppAssets;
pub use config::Config;
