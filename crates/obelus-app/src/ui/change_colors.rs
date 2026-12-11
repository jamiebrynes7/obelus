use gpui_kit::Hsla;
use gpui_kit::component::ThemeColor;

pub fn added(theme: &ThemeColor) -> Hsla {
    theme.success
}

pub fn removed(theme: &ThemeColor) -> Hsla {
    theme.danger
}

pub fn modified(theme: &ThemeColor) -> Hsla {
    theme.warning
}

pub fn renamed(theme: &ThemeColor) -> Hsla {
    theme.magenta
}
