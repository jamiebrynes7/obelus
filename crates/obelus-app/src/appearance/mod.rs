mod app_kit;

use anyhow::anyhow;
use gpui_kit::Result;
use gpui_kit::component::ThemeMode;

use crate::config::Appearance;

use app_kit::AppKitAppearance;

pub enum AppearanceSource {
    System(AppKitAppearance),
    Fixed(ThemeMode),
}

impl AppearanceSource {
    pub fn for_config(appearance: Appearance) -> Result<Self> {
        match appearance {
            Appearance::Fixed(mode) => Ok(Self::Fixed(mode)),
            Appearance::System => AppKitAppearance::on_main_thread()
                .map(Self::System)
                .ok_or_else(|| {
                    anyhow!("the system appearance can only be read from the main thread")
                }),
        }
    }

    pub fn theme_mode(&self) -> ThemeMode {
        match self {
            Self::System(app_kit) => app_kit.theme_mode(),
            Self::Fixed(mode) => *mode,
        }
    }
}
