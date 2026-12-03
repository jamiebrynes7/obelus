use gpui_kit::Hsla;
use gpui_kit::component::ThemeColor;

pub fn added(theme: &ThemeColor) -> Hsla {
    theme.success
}

pub fn removed(theme: &ThemeColor) -> Hsla {
    theme.danger
}
