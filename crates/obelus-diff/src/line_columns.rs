use gpui_kit::Pixels;

#[derive(Clone, Copy)]
pub(crate) struct LineColumns {
    pub gutters: usize,
    pub gutter_width: Pixels,
    pub lane_width: Pixels,
    pub rem: Pixels,
}

impl LineColumns {
    pub(crate) fn gutter_left(&self, gutter: usize) -> Pixels {
        self.rem / 2. + self.gutter_width * gutter as f32
    }

    pub(crate) fn lane_left(&self) -> Pixels {
        self.gutter_left(self.gutters)
    }

    pub(crate) fn text_left(&self) -> Pixels {
        self.lane_left() + self.lane_width + self.rem / 2.
    }

    pub(crate) fn width_around(&self, text: Pixels) -> Pixels {
        self.text_left() + text + self.rem
    }
}
