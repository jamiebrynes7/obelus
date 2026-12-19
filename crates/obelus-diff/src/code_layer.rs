use std::{
    cell::{Cell, RefCell},
    ops::Range,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui_kit::base::{
    ScrollbarHandle, TextSelectionHandle, TextSelectionRegistration, TextSelectionRun,
};
use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, Entity, GlobalElementId, Hitbox,
    HitboxBehavior, InspectorElementId, IntoElement as _, LayoutId, ListState, MouseButton,
    MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollHandle,
    SharedString, StyledText, TextStyleRefinement, WhiteSpace, Window, point, px, size,
};

use super::{
    DiffSide, HoverHandler,
    painted_row::{LineHover, PaintedLine},
    state::{DiffState, encode_key},
    text_selection::word_range,
};

const LONGEST_MULTI_CLICK_GAP: Duration = Duration::from_secs(1);
const LONGEST_TEXT_SELECTION_CHUNK: usize = 512;

#[derive(Default)]
pub(crate) struct CodeGeometry {
    bounds: Bounds<Pixels>,
    scroll_offset: Point<Pixels>,
    multi_click: Cell<Option<(usize, Point<Pixels>, bool)>>,
    lines: Vec<PaintedLine>,
    hover: Cell<LineHover>,
    button_held: Cell<bool>,
    last_press: Cell<Option<Instant>>,
    text_selection_runs: Vec<TextSelectionRun>,
}

impl CodeGeometry {
    fn begin_frame(&mut self, bounds: Bounds<Pixels>) {
        self.bounds = bounds;
        self.text_selection_runs.clear();
        self.begin_pass();
    }

    pub(crate) fn begin_pass(&mut self) {
        self.lines.clear();
    }

    pub(crate) fn place(&mut self, line: PaintedLine) {
        self.lines.push(line);
    }

    #[cfg(test)]
    pub(crate) fn lines(&self) -> &[PaintedLine] {
        &self.lines
    }

    #[cfg(test)]
    pub(crate) fn text_selection_runs(&self) -> &[TextSelectionRun] {
        &self.text_selection_runs
    }

    pub(crate) fn hover(&self) -> LineHover {
        self.hover.get()
    }

    pub(crate) fn painted_width(&self) -> Pixels {
        self.lines
            .iter()
            .map(|line| line.text_bounds.size.width)
            .fold(px(0.), Pixels::max)
    }

    fn follow_scroll(&mut self, offset: Point<Pixels>) {
        let scrolled = self.scroll_offset != offset;
        self.scroll_offset = offset;
        let may_click_again = self
            .last_press
            .get()
            .is_some_and(|pressed| pressed.elapsed() < LONGEST_MULTI_CLICK_GAP);
        if scrolled && !self.button_held.get() && !may_click_again {
            self.last_press.set(None);
        }
    }

    pub(crate) fn key_at(&self, point: Point<Pixels>, side: Option<DiffSide>) -> Option<u64> {
        if let Some((count, position, cursor)) = self.multi_click.get() {
            let line = self.line_nearest(position, None)?;
            let display = line.source_line().display();
            let range = if count >= 3 {
                0..display.len()
            } else {
                word_range(display, line.nearest_index(position))?
            };
            self.multi_click
                .set((!cursor).then_some((count, position, true)));
            return Some(content_key(
                line,
                if cursor { range.end } else { range.start },
            ));
        }
        let point = point + self.bounds.origin + self.scroll_offset;
        let line = self.line_nearest(point, side)?;
        Some(content_key(line, line.nearest_index(point)))
    }

    fn line_nearest(&self, point: Point<Pixels>, side: Option<DiffSide>) -> Option<&PaintedLine> {
        let distance = |line: &PaintedLine| distance_to_bounds(point, line.visible_text);
        let nearer = |a: &&PaintedLine, b: &&PaintedLine| {
            line_distance(point, a.visible_text)
                .cmp(&line_distance(point, b.visible_text))
                .then_with(|| distance(a).total_cmp(&distance(b)))
        };
        let side = side.or_else(|| self.lines.iter().min_by(nearer).map(|line| line.id.side))?;
        self.lines
            .iter()
            .filter(|line| line.id.side == side)
            .min_by(nearer)
    }

    fn hover_at(&self, at: Option<Point<Pixels>>) -> LineHover {
        at.and_then(|at| self.lines.iter().find_map(|line| line.hover_at(at)))
            .unwrap_or_default()
    }

    fn is_in_marker_lane(&self, at: Point<Pixels>) -> bool {
        self.lines
            .iter()
            .any(|line| line.marker_lane.is_some_and(|lane| lane.contains(&at)))
    }
}

fn content_key(line: &PaintedLine, display_offset: usize) -> u64 {
    let source_line = line.source_line();
    encode_key(
        line.id.file,
        line.id.side,
        source_line.source().start + source_line.source_offset(display_offset),
    )
}

pub(super) fn line_distance(point: Point<Pixels>, bounds: Bounds<Pixels>) -> (bool, u32) {
    let outside = point.y < bounds.top() || point.y >= bounds.bottom();
    let distance: f32 = (point.y - bounds.center().y).abs().into();
    (outside, distance.to_bits())
}

fn distance_to_bounds(point: Point<Pixels>, bounds: Bounds<Pixels>) -> f32 {
    let dx: f32 = (bounds.left() - point.x)
        .max(point.x - bounds.right())
        .max(gpui_kit::px(0.))
        .into();
    let dy: f32 = (bounds.top() - point.y)
        .max(point.y - bounds.bottom())
        .max(gpui_kit::px(0.))
        .into();
    dx * dx + dy * dy
}

fn text_selection_chunks(text: &str) -> Vec<Range<usize>> {
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let longest = text.floor_char_boundary(start + LONGEST_TEXT_SELECTION_CHUNK);
        let end = if longest == text.len() {
            longest
        } else {
            text[start..longest]
                .rfind(' ')
                .map_or(longest, |blank| start + blank + 1)
        };
        chunks.push(start..end);
        start = end;
    }
    chunks
}

fn lay_out_for_text_selection(
    line: &PaintedLine,
    window: &mut Window,
    cx: &mut App,
) -> Vec<TextSelectionRun> {
    let display = line.source_line().display();
    if display.len() <= LONGEST_TEXT_SELECTION_CHUNK {
        let run = lay_out_chunk(line, display.clone(), 0, line.text_bounds, window, cx);
        return vec![run];
    }
    if line.text.reorders() {
        return Vec::new();
    }
    text_selection_chunks(display)
        .into_iter()
        .filter_map(|chunk| {
            let span = line.text.span_of(&chunk);
            let bounds = Bounds::new(
                point(line.text_bounds.left() + span.start, line.text_bounds.top()),
                size(span.end - span.start, line.text_bounds.size.height),
            );
            let is_visible = bounds.right() > line.visible_text.left()
                && bounds.left() < line.visible_text.right();
            is_visible.then(|| {
                let text = SharedString::from(display[chunk.clone()].to_owned());
                lay_out_chunk(line, text, chunk.start, bounds, window, cx)
            })
        })
        .collect()
}

fn lay_out_chunk(
    line: &PaintedLine,
    text: SharedString,
    display_offset: usize,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> TextSelectionRun {
    let base = line.text.base();
    let text_style = TextStyleRefinement {
        font_family: Some(base.font.family.clone()),
        font_size: Some(base.size.into()),
        line_height: Some(line.line_height.into()),
        white_space: Some(WhiteSpace::Nowrap),
        ..Default::default()
    };
    let styled = StyledText::new(text.clone());
    let layout = styled.layout().clone();
    let mut element = styled.into_any_element();
    window.with_text_style(Some(text_style), |window| {
        element.layout_as_root(AvailableSpace::min_size(), window, cx);
        element.prepaint_at(bounds.origin, window, cx);
    });
    TextSelectionRun::new(text, layout, bounds.intersect(&line.visible_text))
        .with_document_order(content_key(line, display_offset))
}

#[derive(Clone)]
pub(crate) struct LineInput {
    pub state: Entity<DiffState>,
    pub on_line_hover: Option<HoverHandler>,
}

impl LineInput {
    pub(crate) fn listen(
        &self,
        geometry: &Rc<RefCell<CodeGeometry>>,
        hitbox: &Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !cx.has_active_drag() {
            let hovers = hitbox.is_hovered(window).then(|| window.mouse_position());
            if geometry.borrow().hover_at(hovers) != geometry.borrow().hover() {
                let (input, geometry) = (self.clone(), geometry.clone());
                window.defer(cx, move |window, cx| {
                    input.follow_hover(&geometry, hovers, window, cx)
                });
            }
        }
        window.on_mouse_event({
            let (input, geometry, hitbox) = (self.clone(), geometry.clone(), hitbox.clone());
            move |event: &MouseMoveEvent, phase, window, cx| {
                if !phase.bubble() {
                    return;
                }
                let hovers =
                    (hitbox.is_hovered(window) && !cx.has_active_drag()).then_some(event.position);
                input.follow_hover(&geometry, hovers, window, cx);
                let number = geometry.borrow().hover_at(hovers).number;
                if event.pressed_button == Some(MouseButton::Left)
                    && let Some(number) = number
                {
                    input.state.update(cx, |state, cx| {
                        state.drag_line_selection(number.position(state.files()), cx)
                    });
                }
            }
        });
        window.on_mouse_event({
            let (input, geometry) = (self.clone(), geometry.clone());
            move |_: &MouseExitEvent, phase, window, cx| {
                if phase.bubble() {
                    input.follow_hover(&geometry, None, window, cx);
                }
            }
        });
        window.on_mouse_event({
            let (state, geometry, hitbox) = (self.state.clone(), geometry.clone(), hitbox.clone());
            move |event: &MouseDownEvent, phase, window, cx| {
                if !phase.bubble()
                    || event.button != MouseButton::Left
                    || !hitbox.is_hovered(window)
                {
                    return;
                }
                let (number, in_marker_lane) = {
                    let geometry = geometry.borrow();
                    (
                        geometry.hover_at(Some(event.position)).number,
                        geometry.is_in_marker_lane(event.position),
                    )
                };
                if in_marker_lane {
                    cx.stop_propagation();
                }
                if let Some(number) = number {
                    state.update(cx, |state, cx| {
                        let position = number.position(state.files());
                        state.begin_line_selection(position, event.modifiers.shift, window, cx)
                    });
                }
            }
        });
    }

    fn follow_hover(
        &self,
        geometry: &Rc<RefCell<CodeGeometry>>,
        at: Option<Point<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (hover, before) = {
            let geometry = geometry.borrow();
            let hover = geometry.hover_at(at);
            (hover, geometry.hover.replace(hover))
        };
        if hover.line != before.line
            && let Some(handler) = &self.on_line_hover
        {
            let position = hover
                .line
                .map(|line| line.position(self.state.read(cx).files()));
            handler(position.as_ref(), window, cx);
        }
        if (hover.in_gutter, hover.number) != (before.in_gutter, before.number) {
            self.state.update(cx, |_, cx| cx.notify());
        }
    }
}

pub(crate) struct CodeLayer {
    child: AnyElement,
    scroll: ListState,
    horizontal: ScrollHandle,
    text_selection: TextSelectionHandle,
    geometry: Rc<RefCell<CodeGeometry>>,
    input: LineInput,
}

impl CodeLayer {
    pub fn new(
        child: AnyElement,
        scroll: ListState,
        horizontal: ScrollHandle,
        text_selection: TextSelectionHandle,
        geometry: Rc<RefCell<CodeGeometry>>,
        input: LineInput,
    ) -> Self {
        Self {
            child,
            scroll,
            horizontal,
            text_selection,
            geometry,
            input,
        }
    }
}

fn press(geometry: &RefCell<CodeGeometry>, state: &Entity<DiffState>, cx: &mut App) {
    let geometry = geometry.borrow();
    geometry.button_held.set(true);
    if geometry.last_press.replace(Some(Instant::now())).is_none() {
        state.update(cx, |_, cx| cx.notify());
    }
}

impl Element for CodeLayer {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;
    fn id(&self) -> Option<ElementId> {
        Some(ElementId::NamedInteger(
            "diff-text-selection".into(),
            self.text_selection.entity_id().as_u64(),
        ))
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        self.geometry.borrow_mut().begin_frame(bounds);
        let pieces = self.input.state.read(cx).pieces().clone();
        pieces.borrow_mut().begin_frame();
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        self.child.prepaint(window, cx);
        let mut offset = ScrollbarHandle::offset(&self.scroll);
        offset.x = self.horizontal.offset().x;
        let text_bounds = {
            let mut geometry = self.geometry.borrow_mut();
            geometry.follow_scroll(offset);
            if geometry.last_press.get().is_some() {
                let runs = geometry
                    .lines
                    .iter()
                    .flat_map(|line| lay_out_for_text_selection(line, window, cx))
                    .collect();
                geometry.text_selection_runs = runs;
            }
            geometry
                .lines
                .iter()
                .map(|line| line.visible_text)
                .collect()
        };
        self.text_selection.register(
            TextSelectionRegistration::new(hitbox.clone(), bounds)
                .with_scroll_offset(offset)
                .with_text_bounds(text_bounds)
                .with_rendered_element(&self.text_selection, window, cx),
            window,
            cx,
        );
        hitbox
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let runs = self.geometry.borrow().text_selection_runs.clone();
        self.text_selection.update_runs(&runs, cx);
        self.input.listen(&self.geometry, hitbox, window, cx);
        window.on_mouse_event({
            let geometry = self.geometry.clone();
            let state = self.input.state.clone();
            let hitbox = hitbox.clone();
            move |event: &MouseDownEvent, phase, window, cx| {
                if phase.capture() && event.button == MouseButton::Left {
                    if hitbox.is_hovered(window) {
                        press(&geometry, &state, cx);
                    }
                    geometry
                        .borrow()
                        .multi_click
                        .set((event.click_count >= 2).then_some((
                            event.click_count,
                            event.position,
                            false,
                        )));
                }
            }
        });
        window.on_mouse_event({
            let geometry = self.geometry.clone();
            move |event: &MouseMoveEvent, phase, _, _| {
                if phase.capture() {
                    let geometry = geometry.borrow();
                    if event.pressed_button != Some(MouseButton::Left) {
                        geometry.button_held.set(false);
                    }
                    geometry.multi_click.set(None);
                }
            }
        });
        window.on_mouse_event({
            let geometry = self.geometry.clone();
            move |_: &MouseUpEvent, phase, _, _| {
                if phase.capture() {
                    let geometry = geometry.borrow();
                    geometry.button_held.set(false);
                    geometry.multi_click.set(None);
                }
            }
        });
        self.child.paint(window, cx);
    }
}
