mod json_file;
mod schema;

use std::io;
use std::path::PathBuf;

use gpui_kit::{App, BorrowAppContext, Global};
use obelus_protocol::Home;

use json_file::write_json_file;
use schema::SettingsLayer;

pub trait Setting: Clone + 'static {
    const KEY: &'static str;

    fn default() -> Self;
    fn in_layer(layer: &SettingsLayer) -> Option<Self>;
    fn put_in_layer(layer: &mut SettingsLayer, value: Option<Self>);
}

pub struct Settings {
    configured: SettingsLayer,
    chosen: SettingsLayer,
    chosen_file: PathBuf,
}

impl Global for Settings {}

impl Settings {
    pub fn load(home: &Home) -> Self {
        let chosen_file = home.preferences_file();
        Self {
            configured: SettingsLayer::read(&home.config_file()),
            chosen: SettingsLayer::read(&chosen_file),
            chosen_file,
        }
    }

    pub fn get<S: Setting>(cx: &App) -> S {
        cx.global::<Self>().resolved::<S>()
    }

    pub fn choose<S: Setting>(value: S, cx: &mut App) {
        Self::save_choice::<S>(Some(value), cx);
    }

    pub fn clear_choice<S: Setting>(cx: &mut App) {
        Self::save_choice::<S>(None, cx);
    }

    fn save_choice<S: Setting>(value: Option<S>, cx: &mut App) {
        let saved = cx.update_global::<Self, _>(|settings, _| settings.record_choice::<S>(value));
        if let Err(error) = saved {
            tracing::error!(
                key = S::KEY,
                %error,
                "the setting applies until the app quits but was not saved"
            );
        }
    }

    fn resolved<S: Setting>(&self) -> S {
        self.chosen::<S>().unwrap_or_else(|| self.configured::<S>())
    }

    pub fn configured<S: Setting>(&self) -> S {
        S::in_layer(&self.configured).unwrap_or_else(S::default)
    }

    pub fn chosen<S: Setting>(&self) -> Option<S> {
        S::in_layer(&self.chosen)
    }

    fn record_choice<S: Setting>(&mut self, value: Option<S>) -> io::Result<()> {
        S::put_in_layer(&mut self.chosen, value);
        write_json_file(&self.chosen_file, &self.chosen)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use gpui_kit::TestAppContext;
    use gpui_kit::component::ThemeMode;

    use super::*;
    use crate::appearance::Appearance;

    const DARK: Appearance = Appearance::Fixed(ThemeMode::Dark);
    const LIGHT: Appearance = Appearance::Fixed(ThemeMode::Light);

    fn home_with(config: Option<&str>, preferences: Option<&str>) -> (tempfile::TempDir, Home) {
        let root = tempfile::tempdir().unwrap();
        let home = Home::new(root.path());
        if let Some(config) = config {
            fs::write(home.config_file(), config).unwrap();
        }
        if let Some(preferences) = preferences {
            fs::write(home.preferences_file(), preferences).unwrap();
        }
        (root, home)
    }

    #[test]
    fn a_chosen_value_wins_over_a_configured_one_which_wins_over_the_default() {
        let (_root, home) = home_with(None, None);
        assert_eq!(
            Settings::load(&home).resolved::<Appearance>(),
            Appearance::System
        );

        let (_root, home) = home_with(Some(r#"{"appearance": "light"}"#), None);
        assert_eq!(Settings::load(&home).resolved::<Appearance>(), LIGHT);

        let (_root, home) = home_with(
            Some(r#"{"appearance": "light"}"#),
            Some(r#"{"appearance": "dark"}"#),
        );
        let settings = Settings::load(&home);
        assert_eq!(settings.resolved::<Appearance>(), DARK);
        assert_eq!(settings.configured::<Appearance>(), LIGHT);
        assert_eq!(settings.chosen::<Appearance>(), Some(DARK));
    }

    #[test]
    fn a_choice_is_saved_and_loads_back() {
        let (_root, home) = home_with(None, None);
        let mut settings = Settings::load(&home);

        settings.record_choice::<Appearance>(Some(DARK)).unwrap();

        assert_eq!(settings.resolved::<Appearance>(), DARK);
        assert_eq!(Settings::load(&home).resolved::<Appearance>(), DARK);
    }

    #[test]
    fn clearing_a_choice_returns_to_the_configured_value_and_drops_it_from_the_file() {
        let (_root, home) = home_with(
            Some(r#"{"appearance": "light"}"#),
            Some(r#"{"appearance": "dark"}"#),
        );
        let mut settings = Settings::load(&home);

        settings.record_choice::<Appearance>(None).unwrap();

        assert_eq!(settings.resolved::<Appearance>(), LIGHT);
        assert_eq!(fs::read_to_string(home.preferences_file()).unwrap(), "{}");
    }

    #[gpui_kit::test]
    fn a_choice_made_through_the_app_is_saved_and_clearing_it_returns_to_the_configured_value(
        cx: &mut TestAppContext,
    ) {
        let (_root, home) = home_with(Some(r#"{"appearance": "light"}"#), None);
        cx.update(|cx| cx.set_global(Settings::load(&home)));

        cx.update(|cx| Settings::choose(DARK, cx));
        let chosen = cx.update(|cx| Settings::get::<Appearance>(cx));
        let saved = Settings::load(&home).resolved::<Appearance>();
        cx.update(Settings::clear_choice::<Appearance>);
        let cleared = cx.update(|cx| Settings::get::<Appearance>(cx));

        assert_eq!(chosen, DARK);
        assert_eq!(saved, DARK);
        assert_eq!(cleared, LIGHT);
    }

    #[test]
    fn choosing_never_writes_the_configured_file() {
        let config = r#"{"appearance": "light"}"#;
        let (_root, home) = home_with(Some(config), None);
        let mut settings = Settings::load(&home);

        settings.record_choice::<Appearance>(Some(DARK)).unwrap();

        assert_eq!(fs::read_to_string(home.config_file()).unwrap(), config);
    }

    #[test]
    fn a_file_with_an_unknown_key_or_an_invalid_value_contributes_no_settings() {
        for invalid in [
            r#"{"appearance": "dark", "sidebar_width": 240}"#,
            r#"{"appearance": "sepia"}"#,
            "not json",
        ] {
            let (_root, home) = home_with(Some(r#"{"appearance": "light"}"#), Some(invalid));

            assert_eq!(
                Settings::load(&home).resolved::<Appearance>(),
                LIGHT,
                "{invalid}"
            );
        }
    }
}
