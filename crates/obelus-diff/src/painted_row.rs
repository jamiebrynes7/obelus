use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::accesskit::{self, Action, NodeId, Role};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    App, Bounds, Element, ElementId, Font, GlobalElementId, Hsla, InspectorElementId, LayoutId,
    MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, Pixels, Point, SharedString,
    Style, Window, fill, point, px, relative, size,
};
use smallvec::SmallVec;

use super::{
    CodePresentation, DiffHoverHighlight, DiffLinePosition, DiffSide, HoverHandler, LineLook,
    assembled_text::{AssembledText, CodeFont, ShapedPieces},
    selection::{CodeRun, RunText, SelectionGeometry, merge_highlights, selection_in_line},
    side_label,
    state::{DiffState, encode_key},
};

pub(crate) type Gutters = [Option<(DiffSide, Option<usize>)>; 2];

#[derive(Clone, Copy)]
pub(crate) struct LineCell {
    pub side: DiffSide,
    pub ix: usize,
    pub changed: bool,
    pub gutters: Gutters,
}

#[derive(Clone, Copy)]
pub(crate) enum RowCell {
    Line(LineCell),
    Empty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LineId {
    file: usize,
    side: DiffSide,
    ix: usize,
}

impl LineId {
    fn position(self, code_files: &[super::DiffFile]) -> DiffLinePosition {
        let file = &code_files[self.file];
        DiffLinePosition::new(
            file.path().clone(),
            self.side,
            file.line_number(self.side, self.ix),
        )
    }
}

pub(crate) struct PaintedLine {
    text_line: LineId,
    visible: Bounds<Pixels>,
    numbers: SmallVec<[(Bounds<Pixels>, LineId); 2]>,
    marker_lane: Option<Bounds<Pixels>>,
}

#[derive(Default)]
pub(crate) struct PaintedLines {
    lines: Vec<PaintedLine>,
    hovered: Cell<Option<LineId>>,
    hovered_number: Cell<Option<LineId>>,
}

impl PaintedLines {
    pub(crate) fn clear(&mut self) {
        self.lines.clear();
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    fn line_at(&self, at: Point<Pixels>) -> Option<&PaintedLine> {
        self.lines.iter().find(|line| line.visible.contains(&at))
    }

    fn number_at(&self, at: Point<Pixels>) -> Option<LineId> {
        self.line_at(at)?
            .numbers
            .iter()
            .find_map(|(bounds, line)| bounds.contains(&at).then_some(*line))
    }
}

pub(crate) struct PaintedRow {
    code: Rc<CodePresentation>,
    file: usize,
    cells: SmallVec<[RowCell; 2]>,
    key: u64,
}

impl PaintedRow {
    pub(crate) fn new(code: Rc<CodePresentation>, file: usize, cells: &[RowCell]) -> Self {
        let key = cells
            .iter()
            .find_map(|cell| match cell {
                RowCell::Line(line) => Some(encode_key(file, line.side, line.ix)),
                RowCell::Empty => None,
            })
            .unwrap_or_default();
        Self {
            code,
            file,
            cells: SmallVec::from_slice(cells),
            key,
        }
    }

    fn is_split(&self) -> bool {
        self.cells.len() > 1
    }
}

struct PlacedNumber {
    line: LineId,
    cell: Bounds<Pixels>,
    target: Bounds<Pixels>,
    digits: AssembledText,
    origin: Point<Pixels>,
}

struct PlacedLine {
    bounds: Bounds<Pixels>,
    background: Option<Hsla>,
    numbers: SmallVec<[PlacedNumber; 2]>,
    text: Rc<AssembledText>,
    text_origin: Point<Pixels>,
    text_clip: Bounds<Pixels>,
    spoken: SharedString,
    description: String,
}

pub(crate) struct PlacedRow {
    lines: SmallVec<[PlacedLine; 2]>,
    empty: SmallVec<[Bounds<Pixels>; 1]>,
    divider: Option<Bounds<Pixels>>,
    line_height: Pixels,
    number_nodes: Vec<(NodeId, LineId)>,
}

fn code_font(code: &CodePresentation, color: Hsla, cx: &App) -> CodeFont {
    CodeFont {
        font: Font {
            family: cx.theme().mono_font_family.clone(),
            ..Font::default()
        },
        size: code.font_size,
        color,
    }
}

fn place_line(
    cell: LineCell,
    bounds: Bounds<Pixels>,
    line_height: Pixels,
    row: &PaintedRow,
    pieces: &RefCell<ShapedPieces>,
    window: &mut Window,
    cx: &App,
) -> PlacedLine {
    let code = &row.code;
    let file = row.file;
    let document = &code.files[file];
    let LineCell {
        side,
        ix,
        changed,
        gutters,
    } = cell;
    let look = LineLook::resolve(file, side, ix, changed, &gutters, code, cx);
    let padding = window.rem_size() / 2.;
    let quarter = window.rem_size() / 4.;
    let text_top = window.pixel_snap(bounds.top() + (bounds.size.height - line_height) / 2.);
    let mut x = bounds.left() + padding;

    let numbers_font = code_font(code, cx.theme().muted_foreground, cx);
    let mut numbers: SmallVec<[PlacedNumber; 2]> = SmallVec::new();
    for (side, ix) in gutters.into_iter().flatten() {
        let cell = Bounds::new(
            point(x, bounds.top()),
            size(code.gutter_width, bounds.size.height),
        );
        x += code.gutter_width;
        let Some(ix) = ix else { continue };
        let number = SharedString::from(document.line_number(side, ix).to_string());
        let digits = pieces.borrow_mut().assemble(
            &number,
            &[(0..number.len(), Default::default())],
            &numbers_font,
            window,
        );
        let target = Bounds::new(
            cell.origin,
            size(cell.size.width - quarter, cell.size.height),
        );
        let left = target.right() - quarter - digits.width().ceil();
        numbers.push(PlacedNumber {
            line: LineId { file, side, ix },
            cell,
            target,
            origin: point(window.pixel_snap(left), text_top),
            digits,
        });
    }
    let marker_lane = code.gutter_marker_content.is_some().then(|| {
        let lane = Bounds::new(
            point(x, bounds.top()),
            size(code.row_height, bounds.size.height),
        );
        x += code.row_height;
        lane
    });
    x += padding;

    let line = &document.lines(look.text_side)[look.text_ix];
    let text = line.display();
    let mut layers = look.highlights;
    layers.extend(selection_in_line(
        &code.selection,
        file,
        look.text_side,
        line,
        cx,
    ));
    let assembled = Rc::new(pieces.borrow_mut().assemble(
        text,
        &merge_highlights(text.len(), layers),
        &code_font(code, cx.theme().foreground, cx),
        window,
    ));
    let split_offset = code.split_offset.filter(|_| shows_both_sides(row));
    let text_left = window.pixel_snap(x);
    let text_origin = point(
        window.pixel_snap(x - split_offset.unwrap_or_default()),
        text_top,
    );
    let mask = window.content_mask().bounds;
    let text_clip = if split_offset.is_some() {
        Bounds::from_corners(
            point(text_left, bounds.top()),
            point(bounds.right() - padding, bounds.bottom()),
        )
        .intersect(&mask)
    } else {
        mask
    };
    let text_bounds = Bounds::new(text_origin, size(assembled.width().ceil(), line_height));

    let text_line = LineId {
        file,
        side: look.text_side,
        ix: look.text_ix,
    };
    let mut geometry = code.geometry.borrow_mut();
    geometry.runs.push(CodeRun {
        file,
        side: look.text_side,
        line_ix: look.text_ix,
        display_range: 0..text.len(),
        text: RunText::Painted {
            text: assembled.clone(),
            origin: text_origin,
            line_height,
        },
        bounds: text_bounds,
        visible: text_bounds.intersect(&text_clip),
        document: document.clone(),
    });
    geometry.painted.lines.push(PaintedLine {
        text_line,
        visible: bounds.intersect(&mask),
        numbers: numbers
            .iter()
            .map(|number| (number.target.intersect(&mask), number.line))
            .collect(),
        marker_lane,
    });
    PlacedLine {
        bounds,
        background: if look.selected {
            Some(cx.theme().selection)
        } else {
            changed.then(|| look.status.opacity(0.12))
        },
        numbers,
        text: assembled,
        text_origin,
        text_clip,
        spoken: line.text().clone(),
        description: look.description,
    }
}

fn shows_both_sides(row: &PaintedRow) -> bool {
    row.code.mode == super::DiffMode::Split && !row.code.files[row.file].is_single_column()
}

impl Element for PaintedRow {
    type RequestLayoutState = ();
    type PrepaintState = PlacedRow;

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::NamedInteger("painted-row".into(), self.key))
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
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = self.code.row_height.into();
        style.flex_shrink = 0.;
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> PlacedRow {
        let pieces = self.code.pieces.clone();
        let line_height = window.pixel_snap(self.code.row_height);
        let mut placed = PlacedRow {
            lines: SmallVec::new(),
            empty: SmallVec::new(),
            divider: None,
            line_height,
            number_nodes: Vec::new(),
        };
        let left = bounds.left()
            + self
                .code
                .split_offset
                .filter(|_| self.is_split())
                .unwrap_or_default();
        for (column, cell) in self.cells.iter().enumerate() {
            let cell_bounds = if self.is_split() {
                let column_left = left + self.code.column_width * column as f32;
                let left = window.pixel_snap(column_left);
                let right = window.pixel_snap(column_left + self.code.column_width);
                Bounds::new(
                    point(left, bounds.top()),
                    size(right - left, bounds.size.height),
                )
            } else {
                bounds
            };
            let border = if self.is_split() && column == 0 {
                px(1.)
            } else {
                px(0.)
            };
            if border > px(0.) {
                placed.divider = Some(Bounds::new(
                    point(cell_bounds.right() - border, cell_bounds.top()),
                    size(border, cell_bounds.size.height),
                ));
            }
            match cell {
                RowCell::Empty => placed.empty.push(cell_bounds),
                RowCell::Line(cell) => {
                    let inner = Bounds::new(
                        cell_bounds.origin,
                        size(cell_bounds.size.width - border, cell_bounds.size.height),
                    );
                    placed.lines.push(place_line(
                        *cell,
                        inner,
                        line_height,
                        self,
                        &pieces,
                        window,
                        cx,
                    ));
                }
            }
        }
        placed
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        placed: &mut PlacedRow,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (hovered, hovered_number) = {
            let geometry = self.code.geometry.borrow();
            (
                geometry.painted.hovered.get(),
                geometry.painted.hovered_number.get(),
            )
        };
        let theme = cx.theme();
        let (border, muted, hover) = (theme.border, theme.muted, theme.list_hover);
        let (foreground, highlight) = (theme.foreground, self.code.hover_highlight);
        for empty in &placed.empty {
            window.paint_quad(fill(*empty, muted.opacity(0.3)));
        }
        if let Some(divider) = placed.divider {
            window.paint_quad(fill(divider, border));
        }
        for line in &placed.lines {
            if let Some(background) = line.background {
                window.paint_quad(fill(line.bounds, background));
            }
            for number in &line.numbers {
                let hovers_number = hovered.is_some()
                    && hovered_number == Some(number.line)
                    && matches!(
                        highlight,
                        DiffHoverHighlight::LineNumber | DiffHoverHighlight::Both
                    );
                if hovers_number {
                    window.paint_quad(fill(number.cell, hover));
                }
            }
            let clip = gpui_kit::ContentMask {
                bounds: line.text_clip,
            };
            window.with_content_mask(Some(clip), |window| {
                line.text
                    .paint_backgrounds(line.text_origin, placed.line_height, window)
            });
            let painted = window.paint_layer(|window| {
                for number in &line.numbers {
                    let recolor = (hovered_number == Some(number.line)).then_some(foreground);
                    number.digits.paint_glyphs(
                        number.origin,
                        placed.line_height,
                        recolor,
                        window,
                    )?;
                }
                window.with_content_mask(Some(clip), |window| {
                    line.text
                        .paint_glyphs(line.text_origin, placed.line_height, None, window)
                })
            });
            painted.expect("a shaped glyph can be painted");
        }
        for (node, line) in placed.number_nodes.drain(..) {
            let state = self.code.state.clone();
            let position = line.position(&self.code.files);
            window.on_a11y_action(node, Action::Click, move |_, window, cx| {
                state.update(cx, |state, cx| {
                    state.begin_line_selection(position.clone(), false, window, cx);
                    state.end_line_selection(cx);
                })
            });
        }
    }

    fn a11y_role(&self) -> Option<Role> {
        Some(Role::Group)
    }

    fn a11y_synthetic_children(
        &mut self,
        placed: &mut PlacedRow,
        builder: &mut gpui_kit::A11ySubtreeBuilder,
    ) {
        for line in &placed.lines {
            for number in &line.numbers {
                let id = builder.synthetic_node_id(("number", number.line.side as u8));
                let mut node = accesskit::Node::new(Role::Button);
                node.set_label(number_label(number.line, &self.code));
                node.add_action(Action::Click);
                if builder.push_child(id, node) {
                    placed.number_nodes.push((id, number.line));
                }
            }
            let id = builder.synthetic_node_id(("line", line.description.as_str()));
            let mut node = accesskit::Node::new(Role::Label);
            node.set_value(line.spoken.to_string());
            node.set_description(line.description.clone());
            builder.push_child(id, node);
        }
    }
}

fn number_label(line: LineId, code: &CodePresentation) -> String {
    format!(
        "Select {} line {}",
        side_label(line.side),
        code.files[line.file].line_number(line.side, line.ix)
    )
}

#[derive(Clone)]
pub(crate) struct PaintedLineInput {
    pub state: gpui_kit::Entity<DiffState>,
    pub on_line_hover: Option<HoverHandler>,
}

impl PaintedLineInput {
    pub(crate) fn listen(
        &self,
        geometry: &Rc<RefCell<SelectionGeometry>>,
        hitbox: &gpui_kit::Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !cx.has_active_drag() {
            let hovers = hitbox.is_hovered(window).then(|| window.mouse_position());
            if self.hover_changes(geometry, hovers) {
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
                let number = hovers.and_then(|at| geometry.borrow().painted.number_at(at));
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
                    let in_marker_lane = geometry
                        .painted
                        .line_at(event.position)
                        .and_then(|line| line.marker_lane)
                        .is_some_and(|lane| lane.contains(&event.position));
                    (geometry.painted.number_at(event.position), in_marker_lane)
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

    fn hover_changes(
        &self,
        geometry: &Rc<RefCell<SelectionGeometry>>,
        at: Option<Point<Pixels>>,
    ) -> bool {
        let geometry = geometry.borrow();
        let painted = &geometry.painted;
        let line = at.and_then(|at| painted.line_at(at).map(|line| line.text_line));
        let number = at.and_then(|at| painted.number_at(at));
        painted.hovered.get() != line || painted.hovered_number.get() != number
    }

    fn follow_hover(
        &self,
        geometry: &Rc<RefCell<SelectionGeometry>>,
        at: Option<Point<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (line, line_changed, number_changed) = {
            let geometry = geometry.borrow();
            let painted = &geometry.painted;
            let line = at.and_then(|at| painted.line_at(at).map(|line| line.text_line));
            let number = at.and_then(|at| painted.number_at(at));
            (
                line,
                painted.hovered.replace(line) != line,
                painted.hovered_number.replace(number) != number,
            )
        };
        if line_changed && let Some(handler) = &self.on_line_hover {
            let position = line.map(|line| line.position(self.state.read(cx).files()));
            handler(position.as_ref(), window, cx);
        }
        if number_changed {
            self.state.update(cx, |_, cx| cx.notify());
        }
    }
}
