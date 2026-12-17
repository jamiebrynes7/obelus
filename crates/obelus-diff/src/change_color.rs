use gpui_kit::Hsla;
use gpui_kit::component::ThemeColor;

use crate::DiffSide;

pub fn change_color(side: DiffSide, theme: &ThemeColor) -> Hsla {
    match side {
        DiffSide::Original => theme.danger,
        DiffSide::Modified => theme.success,
    }
}
