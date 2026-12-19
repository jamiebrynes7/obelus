use std::rc::Rc;

use gpui_kit::accesskit::{self, Action, NodeId, Role};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, Font, GlobalElementId, Hsla, InspectorElementId,
    InteractiveElement as _, IntoElement as _, LayoutId, ParentElement as _, Pixels, Point,
    SharedString, Style, Styled as _, Window, div, fill, point, px, relative, size,
};
use smallvec::SmallVec;

use super::{
    CodePresentation, DiffFile, DiffHoverHighlight, DiffLinePosition, DiffSide, LineLook,
    assembled_text::{AssembledText, CodeFont},
    document::SourceLine,
    highlight_layers::merge_highlights,
    side_label,
    text_selection::text_selection_in_line,
};

#[derive(Clone, Copy)]
pub(crate) struct LineCell {
    pub side: DiffSide,
    pub ix: usize,
    pub changed: bool,
}

pub(crate) enum RowCell {
    Line {
        line: LineCell,
        marker: Option<AnyElement>,
    },
    Empty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct LineId {
    pub file: usize,
    pub side: DiffSide,
    pub ix: usize,
}

impl LineId {
    pub(crate) fn position(self, files: &[DiffFile]) -> DiffLinePosition {
        let file = &files[self.file];
        DiffLinePosition::new(
            file.path().clone(),
            self.side,
            file.line_number(self.side, self.ix),
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct LineHover {
    pub line: Option<LineId>,
    pub in_gutter: bool,
    pub number: Option<LineId>,
}

struct GutterTarget {
    line: LineId,
    bounds: Bounds<Pixels>,
    number: Bounds<Pixels>,
}

pub(crate) struct PaintedLine {
    pub id: LineId,
    pub document: DiffFile,
    pub text: Rc<AssembledText>,
    pub text_bounds: Bounds<Pixels>,
    pub visible_text: Bounds<Pixels>,
    pub line_height: Pixels,
    pub marker_lane: Option<Bounds<Pixels>>,
    visible_row: Bounds<Pixels>,
    gutter: GutterTarget,
}

impl PaintedLine {
    pub(crate) fn source_line(&self) -> &SourceLine {
        &self.document.lines(self.id.side)[self.id.ix]
    }

    pub(crate) fn nearest_index(&self, position: Point<Pixels>) -> usize {
        if position.y < self.text_bounds.top() {
            0
        } else if position.y > self.text_bounds.bottom() {
            self.source_line().display().len()
        } else {
            self.text
                .nearest_index(position.x - self.text_bounds.left())
        }
    }

    pub(crate) fn hover_at(&self, at: Point<Pixels>) -> Option<LineHover> {
        if !self.visible_row.contains(&at) {
            return None;
        }
        let gutter = &self.gutter;
        Some(LineHover {
            line: Some(self.id),
            in_gutter: gutter.bounds.contains(&at),
            number: gutter.number.contains(&at).then_some(gutter.line),
        })
    }
}

pub(crate) struct PaintedRow {
    code: Rc<CodePresentation>,
    file: usize,
    cells: SmallVec<[RowCell; 2]>,
    id: ElementId,
}

impl PaintedRow {
    pub(crate) fn new(
        code: Rc<CodePresentation>,
        file: usize,
        cells: impl IntoIterator<Item = RowCell>,
    ) -> Self {
        let cells: SmallVec<[RowCell; 2]> = cells.into_iter().collect();
        let first = cells.iter().find_map(|cell| match cell {
            RowCell::Line { line, .. } => Some((line.side, line.ix)),
            RowCell::Empty => None,
        });
        let id = match first {
            Some((DiffSide::Original, ix)) => ("old-row", ix).into(),
            Some((DiffSide::Modified, ix)) => ("new-row", ix).into(),
            None => "empty-row".into(),
        };
        Self {
            code,
            file,
            cells,
            id,
        }
    }

    fn is_split(&self) -> bool {
        self.cells.len() > 1
    }

    fn split_offset(&self) -> Option<Pixels> {
        self.is_split().then_some(self.code.horizontal_offset)
    }

    fn cell_bounds(&self, column: usize, row: Bounds<Pixels>, window: &Window) -> Bounds<Pixels> {
        let Some(offset) = self.split_offset() else {
            return row;
        };
        let column_left = row.left() + offset + self.code.column_width * column as f32;
        let left = window.pixel_snap(column_left);
        let right = window.pixel_snap(column_left + self.code.column_width);
        Bounds::new(point(left, row.top()), size(right - left, row.size.height))
    }

    fn place_line(
        &self,
        cell: LineCell,
        bounds: Bounds<Pixels>,
        line_height: Pixels,
        window: &mut Window,
        cx: &App,
    ) -> PlacedLine {
        let code = &self.code;
        let file = self.file;
        let document = &code.files[file];
        let look = LineLook::resolve(file, cell.side, cell.ix, cell.changed, code, cx);
        let columns = code.columns(window.rem_size());
        let text_top = window.pixel_snap(bounds.top() + (bounds.size.height - line_height) / 2.);

        let gutter_bounds = Bounds::new(
            point(bounds.left() + columns.gutter_left(), bounds.top()),
            size(columns.gutter_width, bounds.size.height),
        );
        let gutter = PlacedGutter {
            bounds: gutter_bounds,
            number: self.place_number(
                LineId {
                    file,
                    side: cell.side,
                    ix: cell.ix,
                },
                gutter_bounds,
                text_top,
                window,
                cx,
            ),
        };
        let marker_lane = code.gutter_marker_content.is_some().then(|| {
            Bounds::new(
                point(bounds.left() + columns.lane_left(), bounds.top()),
                size(columns.lane_width, bounds.size.height),
            )
        });

        let id = LineId {
            file,
            side: look.text_side,
            ix: look.text_ix,
        };
        let line = &document.lines(id.side)[id.ix];
        let mut layers = look.highlights;
        layers.extend(text_selection_in_line(
            &code.text_selection,
            file,
            id.side,
            line,
            cx,
        ));
        let text = code.pieces.borrow_mut().assemble_line(
            id,
            line.display(),
            merge_highlights(line.display().len(), layers),
            code_font(code, cx.theme().foreground, cx),
            window,
        );
        let text_left = bounds.left() + columns.text_left();
        let mask = window.content_mask().bounds;
        let (scrolled, text_clip) = match self.split_offset() {
            Some(offset) => {
                let column = Bounds::from_corners(
                    point(window.pixel_snap(text_left), bounds.top()),
                    point(bounds.right() - window.rem_size() / 2., bounds.bottom()),
                );
                (offset, column.intersect(&mask))
            }
            None => (px(0.), mask),
        };
        let text_bounds = Bounds::new(
            point(window.pixel_snap(text_left - scrolled), text_top),
            size(text.width().ceil(), line_height),
        );
        code.geometry.borrow_mut().place(PaintedLine {
            id,
            document: document.clone(),
            text: text.clone(),
            text_bounds,
            visible_text: text_bounds.intersect(&text_clip),
            line_height,
            marker_lane,
            visible_row: bounds.intersect(&mask),
            gutter: GutterTarget {
                line: gutter.number.line,
                bounds: gutter.bounds.intersect(&mask),
                number: gutter.number.target.intersect(&mask),
            },
        });
        PlacedLine {
            id,
            column: cell.side,
            bounds,
            background: cell.changed.then(|| look.status.opacity(0.12)),
            line_selection: look
                .line_selected
                .then(|| LineSelectionLook::of(bounds, window, cx)),
            gutter,
            marker_lane,
            text,
            text_bounds,
            text_clip,
            spoken: line.text().clone(),
            description: look.description,
            has_marker: false,
        }
    }

    fn place_number(
        &self,
        line: LineId,
        gutter: Bounds<Pixels>,
        text_top: Pixels,
        window: &mut Window,
        cx: &App,
    ) -> PlacedNumber {
        let quarter = window.rem_size() / 4.;
        let number = self.code.files[line.file].line_number(line.side, line.ix);
        let number = SharedString::from(number.to_string());
        let digits = self.code.pieces.borrow_mut().assemble(
            &number,
            &[(0..number.len(), Default::default())],
            &code_font(&self.code, cx.theme().muted_foreground, cx),
            window,
        );
        let target = Bounds::new(
            gutter.origin,
            size(gutter.size.width - quarter, gutter.size.height),
        );
        let left = target.right() - quarter - digits.width().ceil();
        PlacedNumber {
            line,
            target,
            origin: point(window.pixel_snap(left), text_top),
            digits,
            label: format!(
                "Select {} line {}",
                side_label(line.side),
                self.code.files[line.file].line_number(line.side, line.ix)
            ),
        }
    }
}

struct PlacedNumber {
    line: LineId,
    target: Bounds<Pixels>,
    digits: AssembledText,
    origin: Point<Pixels>,
    label: String,
}

struct PlacedGutter {
    bounds: Bounds<Pixels>,
    number: PlacedNumber,
}

struct LineSelectionLook {
    row: Bounds<Pixels>,
    fill: Hsla,
    edge: Bounds<Pixels>,
    edge_color: Hsla,
}

impl LineSelectionLook {
    const FILL_ALPHA: f32 = 0.2;

    fn of(row: Bounds<Pixels>, window: &Window, cx: &App) -> Self {
        let edge_width = window.pixel_snap(window.rem_size() / 6.);
        Self::new(row, cx.theme().selection, edge_width)
    }

    fn new(row: Bounds<Pixels>, selection: Hsla, edge_width: Pixels) -> Self {
        Self {
            row,
            fill: selection.alpha(Self::FILL_ALPHA),
            edge: Bounds::new(row.origin, size(edge_width, row.size.height)),
            edge_color: selection.alpha(1.),
        }
    }
}

fn row_fills(
    row: Bounds<Pixels>,
    tint: Option<Hsla>,
    hovered_gutter: Option<(Bounds<Pixels>, Hsla)>,
    line_selection: Option<&LineSelectionLook>,
) -> SmallVec<[(Bounds<Pixels>, Hsla); 3]> {
    let mut fills = SmallVec::new();
    fills.extend(tint.map(|tint| (row, tint)));
    match line_selection {
        Some(look) => {
            fills.push((look.row, look.fill));
            fills.push((look.edge, look.edge_color));
        }
        None => fills.extend(hovered_gutter),
    }
    fills
}

struct PlacedLine {
    id: LineId,
    column: DiffSide,
    bounds: Bounds<Pixels>,
    background: Option<Hsla>,
    line_selection: Option<LineSelectionLook>,
    gutter: PlacedGutter,
    marker_lane: Option<Bounds<Pixels>>,
    text: Rc<AssembledText>,
    text_bounds: Bounds<Pixels>,
    text_clip: Bounds<Pixels>,
    spoken: SharedString,
    description: String,
    has_marker: bool,
}

impl PlacedLine {
    fn place_over(
        &self,
        row: (DiffSide, usize),
        marker: Option<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let marker = self.marker_lane.zip(marker).map(|(lane, marker)| {
            over(lane, self.bounds.origin)
                .flex()
                .items_center()
                .justify_center()
                .child(marker)
        });
        if marker.is_none() && !cfg!(feature = "test-support") {
            return None;
        }
        let shown_over = div()
            .id(row_id(row.0, row.1))
            .group("diff-line")
            .relative()
            .size_full();
        #[cfg(feature = "test-support")]
        let shown_over = shown_over.children(self.test_marks());
        let mut shown_over = shown_over.children(marker).into_any_element();
        shown_over.prepaint_as_root(self.bounds.origin, self.bounds.size.into(), window, cx);
        Some(shown_over)
    }

    #[cfg(feature = "test-support")]
    fn test_marks(&self) -> Vec<AnyElement> {
        use gpui_kit::StatefulInteractiveElement as _;
        use gpui_kit::base::TestSupportExt as _;

        let number = &self.gutter.number;
        let number = div()
            .id(match number.line.side {
                DiffSide::Original => "old-gutter",
                DiffSide::Modified => "new-gutter",
            })
            .child(
                over(number.target, self.bounds.origin)
                    .id(("line", number.line.ix))
                    .test_support()
                    .aria_label(number.label.clone()),
            )
            .into_any_element();
        let source = over(self.text_bounds, self.bounds.origin)
            .id("source")
            .test_support()
            .aria_value(self.spoken.clone())
            .into_any_element();
        vec![number, source]
    }

    fn paint(
        &self,
        hover: LineHover,
        highlight: DiffHoverHighlight,
        line_height: Pixels,
        window: &mut Window,
        cx: &App,
    ) {
        let hovered_gutter = (hover.in_gutter
            && hover.line == Some(self.id)
            && highlight == DiffHoverHighlight::LineNumber)
            .then(|| (self.gutter.bounds, cx.theme().list_hover));
        for (bounds, color) in row_fills(
            self.bounds,
            self.background,
            hovered_gutter,
            self.line_selection.as_ref(),
        ) {
            window.paint_quad(fill(bounds, color));
        }
        let clip = gpui_kit::ContentMask {
            bounds: self.text_clip,
        };
        let origin = self.text_bounds.origin;
        window.with_content_mask(Some(clip), |window| {
            self.text.paint_backgrounds(origin, line_height, window)
        });
        window.paint_layer(|window| {
            let number = &self.gutter.number;
            let recolor = (hover.number == Some(number.line)).then_some(cx.theme().foreground);
            number
                .digits
                .paint_glyphs(number.origin, line_height, recolor, window);
            window.with_content_mask(Some(clip), |window| {
                self.text.paint_glyphs(origin, line_height, None, window)
            });
        });
    }
}

pub(crate) struct PlacedRow {
    lines: SmallVec<[PlacedLine; 2]>,
    over_lines: SmallVec<[AnyElement; 2]>,
    empty: SmallVec<[Bounds<Pixels>; 1]>,
    divider: Option<Bounds<Pixels>>,
    line_height: Pixels,
    scale: f32,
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

fn row_id(side: DiffSide, ix: usize) -> ElementId {
    match side {
        DiffSide::Original => ("old", ix).into(),
        DiffSide::Modified => ("new", ix).into(),
    }
}

fn over(bounds: Bounds<Pixels>, origin: Point<Pixels>) -> gpui_kit::Div {
    div()
        .absolute()
        .left(bounds.left() - origin.x)
        .top(bounds.top() - origin.y)
        .w(bounds.size.width)
        .h(bounds.size.height)
}

fn number_node(label: &str, target: Bounds<Pixels>, scale: f32) -> accesskit::Node {
    let mut node = accesskit::Node::new(Role::Button);
    node.set_label(label);
    node.set_bounds(node_bounds(target, scale));
    node.add_action(Action::Click);
    node
}

fn line_node(
    spoken: &str,
    description: &str,
    line_selected: bool,
    text: Bounds<Pixels>,
    scale: f32,
) -> accesskit::Node {
    let mut node = accesskit::Node::new(Role::Label);
    node.set_value(spoken);
    node.set_description(description);
    if line_selected {
        node.set_selected(true);
    }
    node.set_bounds(node_bounds(text, scale));
    node
}

fn node_bounds(bounds: Bounds<Pixels>, scale: f32) -> accesskit::Rect {
    let scaled = |length: Pixels| f64::from(f32::from(length) * scale);
    accesskit::Rect {
        x0: scaled(bounds.left()),
        y0: scaled(bounds.top()),
        x1: scaled(bounds.right()),
        y1: scaled(bounds.bottom()),
    }
}

impl Element for PaintedRow {
    type RequestLayoutState = ();
    type PrepaintState = PlacedRow;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        let line_height = window.pixel_snap(self.code.row_height);
        let mut placed = PlacedRow {
            lines: SmallVec::new(),
            over_lines: SmallVec::new(),
            empty: SmallVec::new(),
            divider: None,
            line_height,
            scale: window.scale_factor(),
            number_nodes: Vec::new(),
        };
        for column in 0..self.cells.len() {
            let mut cell = self.cell_bounds(column, bounds, window);
            if self.is_split() && column == 0 {
                let border = px(1.);
                placed.divider = Some(Bounds::new(
                    point(cell.right() - border, cell.top()),
                    size(border, cell.size.height),
                ));
                cell.size.width -= border;
            }
            let (line, marker) = match &mut self.cells[column] {
                RowCell::Empty => {
                    placed.empty.push(cell);
                    continue;
                }
                RowCell::Line { line, marker } => (*line, marker.take()),
            };
            let mut placed_line = self.place_line(line, cell, line_height, window, cx);
            placed_line.has_marker = marker.is_some();
            placed.over_lines.extend(placed_line.place_over(
                (line.side, line.ix),
                marker,
                window,
                cx,
            ));
            placed.lines.push(placed_line);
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
        let hover = self.code.geometry.borrow().hover();
        for empty in &placed.empty {
            window.paint_quad(fill(*empty, super::empty_side_color(cx)));
        }
        if let Some(divider) = placed.divider {
            window.paint_quad(fill(divider, cx.theme().border));
        }
        for line in &placed.lines {
            line.paint(
                hover,
                self.code.hover_highlight,
                placed.line_height,
                window,
                cx,
            );
        }
        for over_line in &mut placed.over_lines {
            over_line.paint(window, cx);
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
        Some(Role::GenericContainer)
    }

    fn a11y_synthetic_children(
        &mut self,
        placed: &mut PlacedRow,
        builder: &mut gpui_kit::A11ySubtreeBuilder,
    ) {
        let mut marker_nodes = builder.parent_node().children().to_vec().into_iter();
        let mut reading_order = Vec::new();
        for line in &placed.lines {
            let number = &line.gutter.number;
            let id = builder.synthetic_node_id(("number", number.line.side as u8));
            let node = number_node(&number.label, number.target, placed.scale);
            if builder.push_child(id, node) {
                reading_order.push(id);
                placed.number_nodes.push((id, number.line));
            }
            if line.has_marker {
                reading_order.extend(marker_nodes.next());
            }
            let id = builder.synthetic_node_id(("line", line.column as u8));
            let node = line_node(
                &line.spoken,
                &line.description,
                line.line_selection.is_some(),
                line.text_bounds,
                placed.scale,
            );
            if builder.push_child(id, node) {
                reading_order.push(id);
            }
        }
        reading_order.extend(marker_nodes);
        builder.parent_node().set_children(reading_order);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row() -> Bounds<Pixels> {
        Bounds::new(point(px(100.), px(40.)), size(px(600.), px(20.)))
    }

    #[test]
    fn a_line_selected_row_lays_its_fill_and_edge_over_the_change_tint() {
        let tint = gpui_kit::red().opacity(0.12);
        let line_selection_color = gpui_kit::blue().opacity(0.3);
        let look = LineSelectionLook::new(row(), line_selection_color, px(3.));
        let fills = row_fills(row(), Some(tint), None, Some(&look));
        assert_eq!(
            fills.as_slice(),
            [
                (row(), tint),
                (
                    row(),
                    line_selection_color.alpha(LineSelectionLook::FILL_ALPHA)
                ),
                (
                    Bounds::new(row().origin, size(px(3.), row().size.height)),
                    line_selection_color.alpha(1.)
                ),
            ]
        );
    }

    #[test]
    fn a_hovered_number_fills_its_gutter_only_outside_the_line_selection() {
        let gutter = Bounds::new(row().origin, size(px(40.), row().size.height));
        let hover = gpui_kit::black().opacity(0.1);
        assert_eq!(
            row_fills(row(), None, Some((gutter, hover)), None).as_slice(),
            [(gutter, hover)]
        );
        let look = LineSelectionLook::new(row(), gpui_kit::blue(), px(3.));
        assert!(
            !row_fills(row(), None, Some((gutter, hover)), Some(&look)).contains(&(gutter, hover))
        );
    }

    #[test]
    fn accessible_lines_and_numbers_say_where_they_are_in_device_pixels() {
        let at = Bounds::new(point(px(10.), px(20.)), size(px(30.), px(5.)));
        let device = accesskit::Rect {
            x0: 20.,
            y0: 40.,
            x1: 80.,
            y1: 50.,
        };
        assert_eq!(
            line_node("let x;", "Modified line 1", false, at, 2.).bounds(),
            Some(device)
        );
        assert_eq!(
            number_node("Select Modified line 1", at, 2.).bounds(),
            Some(device)
        );
    }
}
