use gpui_kit::{App, Global};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RowDrawing {
    #[default]
    Elements,
    Painted,
}

impl Global for RowDrawing {}

impl RowDrawing {
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }

    pub fn toggle(cx: &mut App) {
        let next = match Self::current(cx) {
            Self::Elements => Self::Painted,
            Self::Painted => Self::Elements,
        };
        next.apply(cx);
    }

    pub fn apply(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }
}
