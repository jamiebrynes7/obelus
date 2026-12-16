use gpui_kit::App;

pub(crate) fn init(cx: &mut App) {
    gpui_kit::init(cx);
    crate::init(cx);
}
