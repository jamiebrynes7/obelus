use std::path::Path;

use gpui_kit::component::ThemeMode;
use serde::{Deserialize, Serialize};

use super::Setting;
use super::json_file::read_json_file;
use crate::appearance::Appearance;

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsLayer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    appearance: Option<AppearanceName>,
}

impl SettingsLayer {
    pub(super) fn read(path: &Path) -> Self {
        read_json_file(path)
            .unwrap_or_else(|error| {
                tracing::error!(%error, "ignoring every setting in a file that fails validation");
                None
            })
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum AppearanceName {
    System,
    Light,
    Dark,
}

impl From<AppearanceName> for Appearance {
    fn from(name: AppearanceName) -> Self {
        match name {
            AppearanceName::System => Self::System,
            AppearanceName::Light => Self::Fixed(ThemeMode::Light),
            AppearanceName::Dark => Self::Fixed(ThemeMode::Dark),
        }
    }
}

impl From<Appearance> for AppearanceName {
    fn from(appearance: Appearance) -> Self {
        match appearance {
            Appearance::System => Self::System,
            Appearance::Fixed(ThemeMode::Light) => Self::Light,
            Appearance::Fixed(ThemeMode::Dark) => Self::Dark,
        }
    }
}

impl Setting for Appearance {
    const KEY: &'static str = "appearance";

    fn default() -> Self {
        Self::System
    }

    fn in_layer(layer: &SettingsLayer) -> Option<Self> {
        layer.appearance.map(Self::from)
    }

    fn put_in_layer(layer: &mut SettingsLayer, value: Option<Self>) {
        layer.appearance = value.map(AppearanceName::from);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_appearance_is_written_as_its_lowercase_name_and_read_back() {
        for (name, appearance) in [
            ("system", Appearance::System),
            ("light", Appearance::Fixed(ThemeMode::Light)),
            ("dark", Appearance::Fixed(ThemeMode::Dark)),
        ] {
            let mut layer = SettingsLayer::default();
            Appearance::put_in_layer(&mut layer, Some(appearance));

            let written = serde_json::to_string(&layer).unwrap();
            let read: SettingsLayer = serde_json::from_str(&written).unwrap();

            assert_eq!(written, format!(r#"{{"appearance":"{name}"}}"#));
            assert_eq!(Appearance::in_layer(&read), Some(appearance));
        }
    }
}
