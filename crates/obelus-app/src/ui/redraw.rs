use gpui_kit::Window;

pub fn redraw_after_this_draw(window: &Window) {
    window.on_next_frame(|window, _| window.refresh());
}
