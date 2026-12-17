use gpui_kit::Hsla;
use gpui_kit::component::ThemeColor;
use obelus_diff::{DiffSide, change_color};

pub fn added(theme: &ThemeColor) -> Hsla {
    change_color(DiffSide::Modified, theme)
}

pub fn removed(theme: &ThemeColor) -> Hsla {
    change_color(DiffSide::Original, theme)
}

pub fn modified(theme: &ThemeColor) -> Hsla {
    theme.warning
}

pub fn renamed(theme: &ThemeColor) -> Hsla {
    theme.magenta
}
