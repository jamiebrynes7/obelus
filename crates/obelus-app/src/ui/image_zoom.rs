use gpui_kit::{Point, point};

const FITTED: f32 = 1.;
const CLOSEST: f32 = 16.;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZoomedView {
    zoom: f32,
    offset: Point<f32>,
}

impl Default for ZoomedView {
    fn default() -> Self {
        Self {
            zoom: FITTED,
            offset: point(0., 0.),
        }
    }
}

impl ZoomedView {
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    pub fn offset(&self) -> Point<f32> {
        self.offset
    }

    pub fn zoom_at(&mut self, at: Point<f32>, factor: f32) {
        let zoom = (self.zoom * factor).clamp(FITTED, CLOSEST);
        let grown = zoom / self.zoom;
        self.offset = point(
            at.x - (at.x - self.offset.x) * grown,
            at.y - (at.y - self.offset.y) * grown,
        );
        self.zoom = zoom;
        self.keep_fitted_image_covered();
    }

    pub fn pan_by(&mut self, delta: Point<f32>) {
        self.offset = point(self.offset.x + delta.x, self.offset.y + delta.y);
        self.keep_fitted_image_covered();
    }

    fn keep_fitted_image_covered(&mut self) {
        let furthest = FITTED - self.zoom;
        self.offset = point(
            self.offset.x.clamp(furthest, 0.),
            self.offset.y.clamp(furthest, 0.),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zoomed(zoom: f32, offset: (f32, f32)) -> ZoomedView {
        ZoomedView {
            zoom,
            offset: point(offset.0, offset.1),
        }
    }

    #[test]
    fn a_view_opens_fitted() {
        assert_eq!(ZoomedView::default(), zoomed(1., (0., 0.)));
    }

    #[test]
    fn zooming_keeps_the_point_under_the_pointer_in_place() {
        let mut view = ZoomedView::default();

        view.zoom_at(point(0.25, 0.75), 2.);

        assert_eq!(view, zoomed(2., (-0.25, -0.75)));
        let under_pointer = |view: &ZoomedView| {
            (
                (0.25 - view.offset.x) / view.zoom,
                (0.75 - view.offset.y) / view.zoom,
            )
        };
        assert_eq!(under_pointer(&view), (0.25, 0.75));
        view.zoom_at(point(0.25, 0.75), 2.);
        assert_eq!(under_pointer(&view), (0.25, 0.75));
    }

    #[test]
    fn zoom_stays_between_fitted_and_closest() {
        let mut view = ZoomedView::default();

        view.zoom_at(point(0.5, 0.5), 0.5);
        assert_eq!(view, ZoomedView::default());

        for _ in 0..10 {
            view.zoom_at(point(0.5, 0.5), 2.);
        }
        assert_eq!(view.zoom(), CLOSEST);
    }

    #[test]
    fn zooming_out_near_an_edge_pulls_the_image_back_over_where_it_fits() {
        let mut view = zoomed(4., (-3., -3.));

        view.zoom_at(point(0., 0.), 0.5);

        assert_eq!(view, zoomed(2., (-1., -1.)));
    }

    #[test]
    fn panning_moves_the_image_but_never_uncovers_where_it_fits() {
        let mut view = zoomed(2., (-0.5, -0.5));

        view.pan_by(point(0.25, -0.25));
        assert_eq!(view, zoomed(2., (-0.25, -0.75)));

        view.pan_by(point(1., -1.));
        assert_eq!(view, zoomed(2., (0., -1.)));
    }

    #[test]
    fn a_fitted_image_does_not_pan() {
        let mut view = ZoomedView::default();

        view.pan_by(point(0.3, -0.3));

        assert_eq!(view, ZoomedView::default());
    }
}
