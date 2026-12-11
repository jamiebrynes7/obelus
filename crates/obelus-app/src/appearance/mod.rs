mod app_kit;

use gpui_kit::component::ThemeMode;

use app_kit::AppKitAppearance;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    System,
    Fixed(ThemeMode),
}

impl Appearance {
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Fixed(ThemeMode::Light) => "Light",
            Self::Fixed(ThemeMode::Dark) => "Dark",
        }
    }
}

pub enum SystemAppearance {
    AppKit(AppKitAppearance),
    Unavailable,
}

impl SystemAppearance {
    pub fn on_this_thread() -> Self {
        AppKitAppearance::on_main_thread().map_or(Self::Unavailable, Self::AppKit)
    }

    pub fn theme_mode_of(&self, appearance: Appearance) -> ThemeMode {
        match (appearance, self) {
            (Appearance::Fixed(mode), _) => mode,
            (Appearance::System, Self::AppKit(app_kit)) => app_kit.theme_mode(),
            (Appearance::System, Self::Unavailable) => ThemeMode::default(),
        }
    }
}
