use std::borrow::Cow;

use anyhow::{Context, Result};
use gpui_kit::App;

pub const UI_FONT_FAMILY: &str = "Inter";
pub const CODE_FONT_FAMILY: &str = "JetBrains Mono";

macro_rules! bundled_font {
    ($file:literal) => {
        include_bytes!(concat!(
            env!(
                "OBELUS_APP_FONTS",
                "build obelus-app inside the flake's devShell, which provides the bundled fonts"
            ),
            "/",
            $file
        ))
        .as_slice()
    };
}

const BUNDLED_FONTS: [&[u8]; 16] = [
    bundled_font!("Inter-Regular.ttf"),
    bundled_font!("Inter-Italic.ttf"),
    bundled_font!("Inter-Medium.ttf"),
    bundled_font!("Inter-MediumItalic.ttf"),
    bundled_font!("Inter-SemiBold.ttf"),
    bundled_font!("Inter-SemiBoldItalic.ttf"),
    bundled_font!("Inter-Bold.ttf"),
    bundled_font!("Inter-BoldItalic.ttf"),
    bundled_font!("JetBrainsMono-Regular.ttf"),
    bundled_font!("JetBrainsMono-Italic.ttf"),
    bundled_font!("JetBrainsMono-Medium.ttf"),
    bundled_font!("JetBrainsMono-MediumItalic.ttf"),
    bundled_font!("JetBrainsMono-SemiBold.ttf"),
    bundled_font!("JetBrainsMono-SemiBoldItalic.ttf"),
    bundled_font!("JetBrainsMono-Bold.ttf"),
    bundled_font!("JetBrainsMono-BoldItalic.ttf"),
];

pub fn register_bundled_fonts(cx: &App) -> Result<()> {
    cx.text_system()
        .add_fonts(BUNDLED_FONTS.map(Cow::Borrowed).to_vec())
        .context("failed to register the bundled fonts")
}
