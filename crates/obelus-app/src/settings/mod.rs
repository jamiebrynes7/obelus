mod schema;

use std::io;
use std::path::{Path, PathBuf};

use gpui_kit::{App, BorrowAppContext, Global};
use obelus_protocol::Home;

use crate::json_file::{read_json_file, write_json_file};

use schema::SettingsLayer;

pub trait Setting: 'static {
    type Value: Clone;
    const KEY: &'static str;

    fn default() -> Self::Value;
    fn in_layer(layer: &SettingsLayer) -> Option<Self::Value>;
    fn put_in_layer(layer: &mut SettingsLayer, value: Option<Self::Value>);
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
            configured: read_layer(&home.config_file()),
            chosen: read_layer(&chosen_file),
            chosen_file,
        }
    }

    pub fn get<S: Setting>(&self) -> S::Value {
        self.chosen::<S>().unwrap_or_else(|| self.configured::<S>())
    }

    pub fn configured<S: Setting>(&self) -> S::Value {
        S::in_layer(&self.configured).unwrap_or_else(S::default)
    }

    pub fn chosen<S: Setting>(&self) -> Option<S::Value> {
        S::in_layer(&self.chosen)
    }

    fn choose<S: Setting>(&mut self, value: Option<S::Value>) -> io::Result<()> {
        S::put_in_layer(&mut self.chosen, value);
        write_json_file(&self.chosen_file, &self.chosen)
    }
}

fn read_layer(path: &Path) -> SettingsLayer {
    read_json_file(path)
        .unwrap_or_else(|error| {
            tracing::error!(%error, "ignoring every setting in a file that fails validation");
            None
        })
        .unwrap_or_default()
}

pub fn get<S: Setting>(cx: &App) -> S::Value {
    cx.global::<Settings>().get::<S>()
}

pub fn set<S: Setting>(value: S::Value, cx: &mut App) {
    choose::<S>(Some(value), cx);
}

pub fn reset<S: Setting>(cx: &mut App) {
    choose::<S>(None, cx);
}

fn choose<S: Setting>(value: Option<S::Value>, cx: &mut App) {
    let saved = cx.update_global::<Settings, _>(|settings, _| settings.choose::<S>(value));
    if let Err(error) = saved {
        tracing::error!(
            key = S::KEY,
            %error,
            "the setting applies until the app quits but was not saved"
        );
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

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
            Settings::load(&home).get::<Appearance>(),
            Appearance::System
        );

        let (_root, home) = home_with(Some(r#"{"appearance": "light"}"#), None);
        assert_eq!(Settings::load(&home).get::<Appearance>(), LIGHT);

        let (_root, home) = home_with(
            Some(r#"{"appearance": "light"}"#),
            Some(r#"{"appearance": "dark"}"#),
        );
        let settings = Settings::load(&home);
        assert_eq!(settings.get::<Appearance>(), DARK);
        assert_eq!(settings.configured::<Appearance>(), LIGHT);
        assert_eq!(settings.chosen::<Appearance>(), Some(DARK));
    }

    #[test]
    fn a_choice_is_saved_and_loads_back() {
        let (_root, home) = home_with(None, None);
        let mut settings = Settings::load(&home);

        settings.choose::<Appearance>(Some(DARK)).unwrap();

        assert_eq!(settings.get::<Appearance>(), DARK);
        assert_eq!(Settings::load(&home).get::<Appearance>(), DARK);
    }

    #[test]
    fn clearing_a_choice_returns_to_the_configured_value_and_drops_it_from_the_file() {
        let (_root, home) = home_with(
            Some(r#"{"appearance": "light"}"#),
            Some(r#"{"appearance": "dark"}"#),
        );
        let mut settings = Settings::load(&home);

        settings.choose::<Appearance>(None).unwrap();

        assert_eq!(settings.get::<Appearance>(), LIGHT);
        assert_eq!(fs::read_to_string(home.preferences_file()).unwrap(), "{}");
    }

    #[test]
    fn choosing_never_writes_the_configured_file() {
        let config = r#"{"appearance": "light"}"#;
        let (_root, home) = home_with(Some(config), None);
        let mut settings = Settings::load(&home);

        settings.choose::<Appearance>(Some(DARK)).unwrap();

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
                Settings::load(&home).get::<Appearance>(),
                LIGHT,
                "{invalid}"
            );
        }
    }
}
