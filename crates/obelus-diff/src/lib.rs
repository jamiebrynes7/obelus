#![expect(
    clippy::single_range_in_vec_init,
    clippy::type_complexity,
    reason = "kept as copied from gpui-kit"
)]

mod assembled_text;
mod decoration;
mod document;
mod language_name;
mod painted_row;
mod parser;
#[cfg(test)]
mod parser_tests;
mod presentation;
mod reference_view;
mod row_drawing;
mod selection;
mod state;
mod syntax_names;

pub use decoration::{DiffGutterMarker, DiffSpanHighlight};
pub use document::{DiffFile, DiffFileStatus, DiffLinePosition, DiffLineRange, DiffSide};
pub use parser::DiffParseError;
pub use row_drawing::RowDrawing;
pub use state::{DiffEvent, DiffState};

use std::{collections::HashMap, rc::Rc, sync::Arc};

use actions::*;
use decoration::{GutterMarkers, SpanHighlights};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Copy, SelectAll},
    scroll::{ScrollableMask, Scrollbar},
    v_flex,
};
use gpui_kit::{
    AnyElement, App, Axis, ClipboardItem, Context, Div, ElementId, Entity, Focusable as _,
    HighlightStyle, Hsla, InteractiveElement as _, IntoElement, KeyBinding, ListOffset, ListState,
    MouseButton, ParentElement as _, Pixels, RenderOnce, SharedString, Stateful,
    StatefulInteractiveElement as _, StyleRefinement, Styled, TextRun, Window, div, list, point,
    prelude::FluentBuilder as _, px,
};
use painted_row::{Gutters, LineCell, PaintedLineInput, PaintedRow, RowCell};
use presentation::FilePresentation;
use selection::{CodeText, SelectionLayer};
use state::{DisplayRow, EXPANSION_LINES, FoldExpansion, LayoutKey, SelectedLines};

mod actions {
    gpui_kit::actions!(
        obelus_diff,
        [
            ScrollUp,
            ScrollDown,
            ScrollLeft,
            ScrollRight,
            PageUp,
            PageDown,
            First,
            Last,
            ExtendUp,
            ExtendDown
        ]
    );
}

const KEY_CONTEXT: &str = "ObelusDiff";

pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", ScrollUp, Some(KEY_CONTEXT)),
        KeyBinding::new("down", ScrollDown, Some(KEY_CONTEXT)),
        KeyBinding::new("left", ScrollLeft, Some(KEY_CONTEXT)),
        KeyBinding::new("right", ScrollRight, Some(KEY_CONTEXT)),
        KeyBinding::new("pageup", PageUp, Some(KEY_CONTEXT)),
        KeyBinding::new("pagedown", PageDown, Some(KEY_CONTEXT)),
        KeyBinding::new("home", First, Some(KEY_CONTEXT)),
        KeyBinding::new("end", Last, Some(KEY_CONTEXT)),
        KeyBinding::new("shift-up", ExtendUp, Some(KEY_CONTEXT)),
        KeyBinding::new("shift-down", ExtendDown, Some(KEY_CONTEXT)),
        KeyBinding::new(
            if cx.platform_info().is_mac() {
                "cmd-c"
            } else {
                "ctrl-c"
            },
            Copy,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            if cx.platform_info().is_mac() {
                "cmd-a"
            } else {
                "ctrl-a"
            },
            SelectAll,
            Some(KEY_CONTEXT),
        ),
    ]);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DiffMode {
    Split,
    #[default]
    Unified,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DiffHoverHighlight {
    #[default]
    None,
    Line,
    LineNumber,
    Both,
}

#[derive(Clone)]
pub struct DiffAnnotation {
    id: ElementId,
    path: SharedString,
    position: Option<DiffLinePosition>,
}

impl DiffAnnotation {
    pub fn line(id: impl Into<ElementId>, position: DiffLinePosition) -> Self {
        Self {
            id: id.into(),
            path: position.path().clone(),
            position: Some(position),
        }
    }
    pub fn file(id: impl Into<ElementId>, path: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            path: path.into(),
            position: None,
        }
    }
    pub fn id(&self) -> &ElementId {
        &self.id
    }
    pub fn path(&self) -> &SharedString {
        &self.path
    }
    pub fn position(&self) -> Option<&DiffLinePosition> {
        self.position.as_ref()
    }
}

type FileRenderer = Rc<dyn Fn(&DiffFile, &mut Window, &mut App) -> AnyElement>;
type AnnotationRenderer = Rc<dyn Fn(&DiffAnnotation, &mut Window, &mut App) -> AnyElement>;
type MarkerRenderer = Rc<dyn Fn(&DiffGutterMarker, &mut Window, &mut App) -> AnyElement>;
type HoverHandler = Rc<dyn Fn(Option<&DiffLinePosition>, &mut Window, &mut App)>;

#[derive(Default)]
struct HeaderSlots {
    content: Option<FileRenderer>,
    suffix: Option<FileRenderer>,
}

#[derive(Default)]
struct Annotations {
    items: Vec<DiffAnnotation>,
    lines: HashMap<DiffLinePosition, Vec<usize>>,
    files: HashMap<SharedString, Vec<usize>>,
}

#[derive(IntoElement)]
pub struct Diff {
    state: Entity<DiffState>,
    style: StyleRefinement,
    hover_highlight: DiffHoverHighlight,
    header: HeaderSlots,
    annotations: Rc<Annotations>,
    annotation_content: Option<AnnotationRenderer>,
    span_highlights: Rc<SpanHighlights>,
    gutter_markers: Rc<GutterMarkers>,
    gutter_marker_content: Option<MarkerRenderer>,
    on_line_hover: Option<HoverHandler>,
}

fn file_renderer<F, E>(render: F) -> FileRenderer
where
    F: Fn(&DiffFile, &mut Window, &mut App) -> E + 'static,
    E: IntoElement,
{
    Rc::new(move |file, window, cx| render(file, window, cx).into_any_element())
}

impl Diff {
    pub fn new(state: &Entity<DiffState>) -> Self {
        Self {
            state: state.clone(),
            style: StyleRefinement::default(),
            hover_highlight: DiffHoverHighlight::default(),
            header: HeaderSlots::default(),
            annotations: Rc::default(),
            annotation_content: None,
            span_highlights: Rc::default(),
            gutter_markers: Rc::default(),
            gutter_marker_content: None,
            on_line_hover: None,
        }
    }
    pub fn hover_highlight(mut self, highlight: DiffHoverHighlight) -> Self {
        self.hover_highlight = highlight;
        self
    }
    pub fn annotations(mut self, annotations: impl IntoIterator<Item = DiffAnnotation>) -> Self {
        let mut index = Annotations {
            items: annotations.into_iter().collect(),
            ..Annotations::default()
        };
        for (ix, annotation) in index.items.iter().enumerate() {
            match &annotation.position {
                Some(position) => index.lines.entry(position.clone()).or_default().push(ix),
                None => index
                    .files
                    .entry(annotation.path.clone())
                    .or_default()
                    .push(ix),
            }
        }
        self.annotations = Rc::new(index);
        self
    }
    pub fn render_annotation<F, E>(mut self, render: F) -> Self
    where
        F: Fn(&DiffAnnotation, &mut Window, &mut App) -> E + 'static,
        E: IntoElement,
    {
        self.annotation_content = Some(Rc::new(move |annotation, window, cx| {
            render(annotation, window, cx).into_any_element()
        }));
        self
    }
    pub fn span_highlights(
        mut self,
        highlights: impl IntoIterator<Item = DiffSpanHighlight>,
    ) -> Self {
        self.span_highlights = Rc::new(SpanHighlights::new(highlights));
        self
    }
    pub fn gutter_markers(mut self, markers: impl IntoIterator<Item = DiffGutterMarker>) -> Self {
        self.gutter_markers = Rc::new(GutterMarkers::new(markers));
        self
    }
    pub fn render_gutter_marker<F, E>(mut self, render: F) -> Self
    where
        F: Fn(&DiffGutterMarker, &mut Window, &mut App) -> E + 'static,
        E: IntoElement,
    {
        self.gutter_marker_content = Some(Rc::new(move |marker, window, cx| {
            render(marker, window, cx).into_any_element()
        }));
        self
    }
    pub fn render_header<F, E>(mut self, render: F) -> Self
    where
        F: Fn(&DiffFile, &mut Window, &mut App) -> E + 'static,
        E: IntoElement,
    {
        self.header.content = Some(file_renderer(render));
        self
    }
    pub fn render_header_suffix<F, E>(mut self, render: F) -> Self
    where
        F: Fn(&DiffFile, &mut Window, &mut App) -> E + 'static,
        E: IntoElement,
    {
        self.header.suffix = Some(file_renderer(render));
        self
    }
    pub fn on_line_hover<F>(mut self, handler: F) -> Self
    where
        F: Fn(Option<&DiffLinePosition>, &mut Window, &mut App) + 'static,
    {
        self.on_line_hover = Some(Rc::new(handler));
        self
    }
}
impl Styled for Diff {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Diff {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.clone();
        state.update(cx, |state, cx| render_diff(self, state, window, cx))
    }
}

fn render_diff(
    props: Diff,
    state: &mut DiffState,
    window: &mut Window,
    cx: &mut Context<DiffState>,
) -> AnyElement {
    state.ensure_presentation(cx);
    let rem = window.rem_size();
    let font_size = rem * (f32::from(cx.theme().mono_font_size) / 16.);
    let font_family = cx.theme().mono_font_family.clone();
    let row_height = font_size * 1.6;
    let digits = state
        .files()
        .iter()
        .map(|file| file.line_number_digits())
        .max()
        .unwrap_or(1);
    let gutter_width = font_size * 0.7 * digits as f32 + rem;
    let mode = state.mode();
    let marker_lane = !props.gutter_markers.is_empty() && props.gutter_marker_content.is_some();
    let lane_width = if marker_lane { row_height } else { px(0.) };
    let layout = LayoutKey::new(rem, font_size, font_family.clone(), mode, marker_lane);
    if state.update_layout(layout, row_height) {
        let width = measure_code_width(
            state.files(),
            font_size,
            &font_family,
            gutter_width,
            lane_width,
            mode,
            window,
            cx,
        );
        state.set_content_width(width);
    }
    state.sync_annotations(&props.annotations.items);
    let viewport_width = state.viewport().width;
    let (content_width, column_width, split_offset) = if mode == DiffMode::Split {
        let column = viewport_width / 2.;
        let overflow = (state.content_width() / 2. - column).max(px(0.));
        let offset = (-state.horizontal_scroll().offset().x)
            .max(px(0.))
            .min(overflow);
        (viewport_width + overflow, column, Some(offset))
    } else {
        let width = state.content_width().max(viewport_width);
        (width, width, None)
    };
    let code = Rc::new(CodePresentation {
        files: state.files().to_vec(),
        presentations: state.presentations().to_vec(),
        mode,
        content_width,
        column_width,
        split_offset,
        font_size,
        row_height,
        gutter_width,
        hover_highlight: props.hover_highlight,
        header: props.header,
        annotations: props.annotations.clone(),
        annotation_content: props.annotation_content,
        span_highlights: props.span_highlights,
        gutter_markers: props.gutter_markers,
        gutter_marker_content: props.gutter_marker_content.filter(|_| marker_lane),
        on_line_hover: props.on_line_hover,
        selection: state.selection().clone(),
        selected: state.selected_span(),
        geometry: state.geometry().clone(),
        pieces: state.pieces().clone(),
        drawing: RowDrawing::current(cx),
        state: cx.entity(),
    });
    let painted_input = PaintedLineInput {
        state: cx.entity(),
        on_line_hover: code.on_line_hover.clone(),
    };
    let rows = state.rows().clone();
    let scrollbar = state.list().clone();
    let horizontal = state.horizontal_scroll().clone();
    let has_rows = !rows.is_empty();
    let pinned = has_rows
        .then(|| {
            pinned_file(
                rows.as_slice(),
                state.header_rows(),
                scrollbar.logical_scroll_top(),
            )
        })
        .flatten()
        .map(|file| {
            let next_header = state.header_rows().get(file + 1).copied();
            let slide = pinned_slide(next_header, state.pinned_bar_height(), &scrollbar);
            let placement = HeaderPlacement::resolve(state, code.files[file].path());
            let background = props
                .style
                .background
                .clone()
                .unwrap_or_else(|| cx.theme().background.into());
            let entity = cx.entity();
            render_pinned_header(
                file,
                content_width,
                slide,
                placement,
                background,
                entity,
                &code,
                window,
                cx,
            )
        });
    let label = match state.files() {
        [file] => format!("Diff for {name}", name = file.path().as_str()).to_string(),
        files => format!("Diff for {count} files", count = files.len()).to_string(),
    };
    let body = div()
        .id("diff-body")
        .relative()
        .min_h_0()
        .min_w_0()
        .flex_1()
        .child(SelectionLayer::new(
            div()
                .id("diff-horizontal")
                .size_full()
                .overflow_x_hidden()
                .track_scroll(&horizontal)
                .child({
                    let entity = cx.entity();
                    gpui_kit::base::ScrollBounce::new(
                        "diff-bounce",
                        &scrollbar,
                        list(scrollbar.clone(), move |ix, window, cx| {
                            let row = &rows[ix];
                            if let Some(painted) = painted_row(row, &code, window, cx) {
                                return painted;
                            }
                            div()
                                .id(("diff-file", row.file()))
                                .w_full()
                                .child(render_row(row, code.clone(), window, cx))
                                .into_any_element()
                        })
                        .w(content_width)
                        .h_full(),
                    )
                    .on_scroll(move |_, cx| {
                        entity.update(cx, |_, cx| cx.emit(DiffEvent::Scrolled));
                    })
                })
                .children(pinned)
                .into_any_element(),
            scrollbar.clone(),
            horizontal.clone(),
            state.selection().clone(),
            state.geometry().clone(),
            painted_input,
        ))
        .when(has_rows, |this| {
            this.child(
                ScrollableMask::new(Axis::Horizontal, &horizontal).id("diff-horizontal-wheel"),
            )
        })
        .when(has_rows, |this| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .child(Scrollbar::vertical(&scrollbar).viewport_from_layout()),
            )
            .child(Scrollbar::horizontal(&horizontal))
        })
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| this.end_line_selection(cx)),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| this.end_line_selection(cx)),
        )
        .on_action(cx.listener(|this, _: &ScrollUp, window, cx| {
            if !body_focused(this, window, cx) {
                return;
            }
            this.list().scroll_by(-window.rem_size() * 1.5);
            cx.notify();
        }))
        .on_action(cx.listener(|this, _: &ScrollDown, window, cx| {
            if !body_focused(this, window, cx) {
                return;
            }
            this.list().scroll_by(window.rem_size() * 1.5);
            cx.notify();
        }))
        .on_action(cx.listener(|this, _: &ScrollLeft, window, cx| {
            if !body_focused(this, window, cx) {
                return;
            }
            let offset = this.horizontal_scroll().offset();
            this.horizontal_scroll()
                .set_offset(point(offset.x + window.rem_size() * 3., offset.y));
            cx.notify();
        }))
        .on_action(cx.listener(|this, _: &ScrollRight, window, cx| {
            if !body_focused(this, window, cx) {
                return;
            }
            let offset = this.horizontal_scroll().offset();
            this.horizontal_scroll()
                .set_offset(point(offset.x - window.rem_size() * 3., offset.y));
            cx.notify();
        }))
        .on_action(cx.listener(|this, _: &PageUp, window, cx| {
            if !body_focused(this, window, cx) {
                return;
            }
            this.list().scroll_by(-this.viewport().height * 0.9);
            cx.notify();
        }))
        .on_action(cx.listener(|this, _: &PageDown, window, cx| {
            if !body_focused(this, window, cx) {
                return;
            }
            this.list().scroll_by(this.viewport().height * 0.9);
            cx.notify();
        }))
        .on_action(cx.listener(|this, _: &First, window, cx| {
            if !body_focused(this, window, cx) {
                return;
            }
            this.list().scroll_to(ListOffset::default());
            cx.notify();
        }))
        .on_action(cx.listener(|this, _: &Last, window, cx| {
            if !body_focused(this, window, cx) {
                return;
            }
            this.list().scroll_to_end();
            cx.notify();
        }))
        .on_action(cx.listener(|this, _: &ExtendUp, window, cx| {
            if !body_focused(this, window, cx) {
                return;
            }
            this.keyboard_select(-1, true, window, cx)
        }))
        .on_action(cx.listener(|this, _: &ExtendDown, window, cx| {
            if !body_focused(this, window, cx) {
                return;
            }
            this.keyboard_select(1, true, window, cx)
        }))
        .on_action(cx.listener(|this, _: &SelectAll, window, cx| {
            if body_focused(this, window, cx) {
                this.select_all(window, cx);
            }
        }))
        .on_action(cx.listener(|this, _: &Copy, window, cx| {
            if !body_focused(this, window, cx) {
                return;
            }
            let text = this.selected_text(cx);
            if text.is_empty() {
                cx.propagate();
            } else {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
            }
        }))
        .child(
            gpui_kit::canvas(
                {
                    let state = cx.entity();
                    move |bounds, _, cx| {
                        state.update(cx, |state, cx| {
                            let rehinted = state.keep_row_height_hint();
                            let painted = state.geometry().borrow().painted_width();
                            let painted = code_width(painted, gutter_width, lane_width, rem, mode);
                            if state.record_paint(bounds.size, painted) || rehinted {
                                cx.notify();
                            }
                        });
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full(),
        )
        .test_support()
        .track_focus(&state.focus_handle(cx))
        .key_context(KEY_CONTEXT)
        .role(gpui_kit::accesskit::Role::Document)
        .aria_label(label);
    v_flex()
        .id(("diff", cx.entity_id()))
        .size_full()
        .min_w_0()
        .min_h_0()
        .bg(cx.theme().background)
        .text_color(cx.theme().foreground)
        .text_sm()
        .border_1()
        .border_color(cx.theme().border)
        .child(body)
        .refine_style(&props.style)
        .into_any_element()
}

fn body_focused(state: &DiffState, window: &Window, cx: &mut Context<DiffState>) -> bool {
    if state.focus_handle(cx).is_focused(window) {
        true
    } else {
        cx.propagate();
        false
    }
}

struct CodePresentation {
    files: Vec<DiffFile>,
    presentations: Vec<Option<Arc<FilePresentation>>>,
    mode: DiffMode,
    content_width: Pixels,
    column_width: Pixels,
    split_offset: Option<Pixels>,
    font_size: Pixels,
    row_height: Pixels,
    gutter_width: Pixels,
    hover_highlight: DiffHoverHighlight,
    header: HeaderSlots,
    annotations: Rc<Annotations>,
    annotation_content: Option<AnnotationRenderer>,
    span_highlights: Rc<SpanHighlights>,
    gutter_markers: Rc<GutterMarkers>,
    gutter_marker_content: Option<MarkerRenderer>,
    on_line_hover: Option<HoverHandler>,
    selection: gpui_kit::base::TextSelectionHandle,
    selected: Option<SelectedLines>,
    geometry: Rc<std::cell::RefCell<selection::SelectionGeometry>>,
    pieces: Rc<std::cell::RefCell<assembled_text::ShapedPieces>>,
    drawing: RowDrawing,
    state: Entity<DiffState>,
}

impl CodePresentation {
    fn position(&self, file: usize, side: DiffSide, ix: usize) -> DiffLinePosition {
        let document = &self.files[file];
        DiffLinePosition::new(
            document.path().clone(),
            side,
            document.line_number(side, ix),
        )
    }

    fn marker_at(&self, file: usize, side: DiffSide, ix: usize) -> Option<&DiffGutterMarker> {
        self.gutter_marker_content.as_ref()?;
        self.gutter_markers.at(&self.position(file, side, ix))
    }

    fn is_selected(&self, file: usize, side: DiffSide, ix: usize) -> bool {
        self.selected
            .as_ref()
            .is_some_and(|selected| selected.contains(&self.files, file, side, ix))
    }
}

fn code_width(
    width: Pixels,
    gutter_width: Pixels,
    lane_width: Pixels,
    rem: Pixels,
    mode: DiffMode,
) -> Pixels {
    if mode == DiffMode::Split {
        (width + gutter_width + lane_width + rem * 2.) * 2.
    } else {
        width + gutter_width * 2. + lane_width + rem * 2.
    }
}

#[allow(clippy::too_many_arguments)]
fn measure_code_width(
    files: &[DiffFile],
    font_size: Pixels,
    family: &SharedString,
    gutter_width: Pixels,
    lane_width: Pixels,
    mode: DiffMode,
    window: &mut Window,
    cx: &App,
) -> Pixels {
    const CANDIDATES: usize = 8;
    let mut candidates: Vec<(usize, &SharedString)> = Vec::with_capacity(CANDIDATES + 1);
    for file in files {
        for side in [DiffSide::Original, DiffSide::Modified] {
            for line in file.lines(side) {
                let cells = unicode_width::UnicodeWidthStr::width(line.display().as_str());
                if candidates.len() == CANDIDATES
                    && candidates
                        .last()
                        .is_some_and(|(widest, _)| *widest >= cells)
                {
                    continue;
                }
                let ix = candidates.partition_point(|(widest, _)| *widest >= cells);
                candidates.insert(ix, (cells, line.display()));
                candidates.truncate(CANDIDATES);
            }
        }
    }
    let font = gpui_kit::Font {
        family: family.clone(),
        ..Default::default()
    };
    let width = candidates
        .into_iter()
        .map(|(_, text)| {
            window
                .text_system()
                .shape_line(
                    text.clone(),
                    font_size,
                    &[TextRun {
                        len: text.len(),
                        font: font.clone(),
                        color: cx.theme().foreground,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    }],
                    None,
                )
                .width
        })
        .fold(px(0.), Pixels::max);
    code_width(width, gutter_width, lane_width, window.rem_size(), mode)
}

fn painted_row(
    row: &DisplayRow,
    code: &Rc<CodePresentation>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    if code.drawing != RowDrawing::Painted {
        return None;
    }
    let DisplayRow::Code {
        file,
        original,
        modified,
        changed,
    } = *row
    else {
        return None;
    };
    let single_column = code.files[file].is_single_column();
    let lines: &[(DiffSide, Option<usize>, Option<usize>)] = &[
        (DiffSide::Original, original, modified),
        (DiffSide::Modified, modified, original),
    ];
    for (side, ix, other_ix) in lines {
        let Some(ix) = *ix else { continue };
        let other_ix = if code.mode == DiffMode::Split && !single_column {
            *other_ix
        } else {
            code.files[file].lines(*side)[ix].counterpart()
        };
        if code.marker_at(file, *side, ix).is_some()
            || !line_extras(file, *side, ix, other_ix, changed, code, window, cx).is_empty()
        {
            return None;
        }
    }
    let line = |side, ix, gutters| {
        RowCell::Line(LineCell {
            side,
            ix,
            changed,
            gutters,
        })
    };
    let row = if code.mode == DiffMode::Split && !single_column {
        let cells = [
            (DiffSide::Original, original),
            (DiffSide::Modified, modified),
        ]
        .map(|(side, ix)| {
            ix.map_or(RowCell::Empty, |ix| {
                line(side, ix, [Some((side, Some(ix))), None])
            })
        });
        PaintedRow::new(code.clone(), file, &cells)
    } else {
        let (side, ix) = modified
            .map(|ix| (DiffSide::Modified, ix))
            .or(original.map(|ix| (DiffSide::Original, ix)))?;
        let gutters = unified_gutters(original, modified, single_column);
        PaintedRow::new(code.clone(), file, &[line(side, ix, gutters)])
    };
    Some(row.into_any_element())
}

fn unified_gutters(
    original: Option<usize>,
    modified: Option<usize>,
    single_column: bool,
) -> Gutters {
    if single_column {
        [Some((DiffSide::Modified, modified)), None]
    } else {
        [
            Some((DiffSide::Original, original)),
            Some((DiffSide::Modified, modified)),
        ]
    }
}

fn render_row(
    row: &DisplayRow,
    code: Rc<CodePresentation>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    match row {
        DisplayRow::File(file) => render_file_header(*file, &code, window, cx),
        DisplayRow::Notice(file) => render_notice(&code.files[*file], cx),
        DisplayRow::Hunk { file, hunk } => render_hunk_separator(*file, *hunk, &code, cx),
        DisplayRow::Fold { file, pairs } => render_fold(*file, pairs.clone(), &code, cx),
        DisplayRow::Code {
            file,
            original,
            modified,
            changed,
        } => {
            if code.mode == DiffMode::Split && !code.files[*file].is_single_column() {
                h_flex()
                    .items_stretch()
                    .w_full()
                    .when_some(code.split_offset, |this, offset| {
                        this.relative().left(offset)
                    })
                    .child(render_cell(
                        *file,
                        DiffSide::Original,
                        *original,
                        *modified,
                        *changed,
                        code.clone(),
                        window,
                        cx,
                    ))
                    .child(render_cell(
                        *file,
                        DiffSide::Modified,
                        *modified,
                        *original,
                        *changed,
                        code,
                        window,
                        cx,
                    ))
                    .into_any_element()
            } else {
                let (side, ix) = match (original, modified) {
                    (_, Some(modified)) => (DiffSide::Modified, *modified),
                    (Some(original), None) => (DiffSide::Original, *original),
                    (None, None) => unreachable!("a code row shows at least one side"),
                };
                render_unified_cell(
                    *file,
                    side,
                    ix,
                    (*original, *modified),
                    *changed,
                    code,
                    window,
                    cx,
                )
            }
        }
    }
}

fn render_hunk_separator(
    file: usize,
    hunk: usize,
    code: &CodePresentation,
    cx: &App,
) -> AnyElement {
    h_flex()
        .w_full()
        .h_6()
        .px_3()
        .bg(cx.theme().muted.opacity(0.35))
        .text_xs()
        .text_color(cx.theme().muted_foreground)
        .child(code.files[file].hunks()[hunk].label().clone())
        .into_any_element()
}

fn render_fold(
    file: usize,
    pairs: std::ops::Range<usize>,
    code: &CodePresentation,
    cx: &App,
) -> AnyElement {
    let document = &code.files[file];
    let hunk = document
        .hunks()
        .iter()
        .find(|hunk| hunk.pairs().contains(&pairs.start))
        .map_or(0..document.pairs().len(), |hunk| hunk.pairs());
    let lines = EXPANSION_LINES;
    let partial = pairs.len() > lines;
    let expand = |id: (&'static str, usize), expansion: FoldExpansion| {
        let state = code.state.clone();
        let pairs = pairs.clone();
        Button::new(id)
            .ghost()
            .xsmall()
            .w_auto()
            .text_color(cx.theme().muted_foreground)
            .on_click(move |_, _, cx| {
                state.update(cx, |state, cx| {
                    state.expand_fold(file, pairs.clone(), expansion, cx)
                })
            })
    };
    h_flex()
        .w_full()
        .h_6()
        .px_2()
        .gap_1()
        .bg(cx.theme().muted.opacity(0.35))
        .when(partial && pairs.start > hunk.start, |this| {
            this.child(
                expand(("expand-down", pairs.start), FoldExpansion::Down)
                    .icon(IconName::ArrowDown)
                    .accessibility_label(
                        format!("Show {count} lines below", count = lines).to_string(),
                    ),
            )
        })
        .when(partial && pairs.end < hunk.end, |this| {
            this.child(
                expand(("expand-up", pairs.start), FoldExpansion::Up)
                    .icon(IconName::ArrowUp)
                    .accessibility_label(
                        format!("Show {count} lines above", count = lines).to_string(),
                    ),
            )
        })
        .child(
            expand(("expand", pairs.start), FoldExpansion::All)
                .icon(if partial {
                    IconName::ChevronsUpDown
                } else {
                    IconName::ChevronDown
                })
                .label(format!("{count} unchanged lines", count = pairs.len()).to_string())
                .accessibility_label(
                    format!("Expand {count} unchanged lines", count = pairs.len()).to_string(),
                ),
        )
        .into_any_element()
}

fn render_file_header(
    file: usize,
    code: &CodePresentation,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let placement = HeaderPlacement::resolve(code.state.read(cx), code.files[file].path());
    file_header_bar(file, code, placement, window, cx)
        .children(file_annotations(file, code, window, cx))
        .test_support()
        .into_any_element()
}

#[derive(Clone, Copy)]
struct HeaderPlacement {
    pin: Pixels,
    viewport: Pixels,
    collapsed: bool,
}

impl HeaderPlacement {
    fn resolve(state: &DiffState, path: &str) -> Self {
        Self {
            pin: -state.horizontal_scroll().offset().x,
            viewport: state.viewport().width,
            collapsed: state.is_file_collapsed(path),
        }
    }
}

fn pinned_file(rows: &[DisplayRow], header_rows: &[usize], top: ListOffset) -> Option<usize> {
    let file = rows.get(top.item_ix)?.file();
    let header_ix = *header_rows.get(file)?;
    (top.item_ix > header_ix || top.offset_in_item > px(0.)).then_some(file)
}

fn pinned_slide(next_header: Option<usize>, bar: Option<Pixels>, list: &ListState) -> Pixels {
    let (Some(bounds), Some(bar)) = (next_header.and_then(|ix| list.bounds_for_item(ix)), bar)
    else {
        return px(0.);
    };
    let gap = bounds.top() - list.viewport_bounds().top();
    if gap < bar { gap - bar } else { px(0.) }
}

#[allow(clippy::too_many_arguments)]
fn render_pinned_header(
    file: usize,
    strip_width: Pixels,
    slide: Pixels,
    placement: HeaderPlacement,
    background: gpui_kit::Fill,
    state: Entity<DiffState>,
    code: &Rc<CodePresentation>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    div()
        .id(("diff-pinned-header", file))
        .absolute()
        .top_0()
        .left_0()
        .w(strip_width)
        .overflow_hidden()
        .child(
            file_header_bar(file, code, placement, window, cx)
                .mt(slide)
                .bg(background)
                .child(
                    gpui_kit::canvas(
                        move |bounds, _, cx| {
                            state.update(cx, |state, _| {
                                state.record_pinned_bar(bounds.size.height);
                            });
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                ),
        )
        .into_any_element()
}

fn file_header_bar(
    file: usize,
    code: &CodePresentation,
    placement: HeaderPlacement,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let document = &code.files[file];
    let foreground = cx.theme().muted_foreground;
    let border = cx.theme().border;
    let collapsed = placement.collapsed;
    let content = if let Some(render) = &code.header.content {
        render(document, window, cx)
    } else {
        let name: SharedString = match (document.original_path(), document.modified_path()) {
            (Some(old), Some(new)) if old != new => format!("{old} → {new}").into(),
            _ => document.path().clone(),
        };
        let suffix = code
            .header
            .suffix
            .as_ref()
            .map(|render| render(document, window, cx));
        let status = match document.status() {
            DiffFileStatus::Added => Some("Added file"),
            DiffFileStatus::Deleted => Some("Deleted file"),
            DiffFileStatus::Renamed => Some("Renamed"),
            DiffFileStatus::Copied => Some("Copied"),
            _ => None,
        };
        let statistics = !document.is_single_column();
        h_flex()
            .w_full()
            .min_w_0()
            .gap_2()
            .child(
                h_flex()
                    .min_w_0()
                    .flex_1()
                    .child(div().min_w_0().truncate().font_medium().child(name)),
            )
            .when(statistics, |this| {
                this.child(div().text_xs().text_color(foreground).child(format!(
                    "+{} −{}",
                    document.additions(),
                    document.deletions()
                )))
            })
            .when_some(status, |this, status| {
                this.child(
                    div()
                        .text_xs()
                        .text_color(foreground)
                        .child(status.to_string()),
                )
            })
            .children(suffix)
            .into_any_element()
    };
    let state = code.state.clone();
    let name = document.path().clone();
    let pin = placement.pin;
    let viewport = placement.viewport;
    v_flex()
        .id("file-header")
        .map(|this| {
            if viewport > px(0.) {
                this.w(viewport).ml(pin)
            } else {
                this.w_full()
            }
        })
        .when(file > 0, |this| this.border_t_1())
        .border_b_1()
        .border_color(border)
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .pl_1()
                .pr_3()
                .py_1()
                .gap_1()
                .child(
                    Button::new("collapse-file")
                        .ghost()
                        .xsmall()
                        .icon(if collapsed {
                            IconName::ChevronRight
                        } else {
                            IconName::ChevronDown
                        })
                        .accessibility_label(
                            if collapsed {
                                format!("Expand {name}", name = name.as_str())
                            } else {
                                format!("Collapse {name}", name = name.as_str())
                            }
                            .to_string(),
                        )
                        .on_click(move |_, _, cx| {
                            state.update(cx, |state, cx| state.toggle_file_collapsed(file, cx))
                        }),
                )
                .child(div().flex_1().min_w_0().child(content)),
        )
}

fn file_annotations(
    file: usize,
    code: &CodePresentation,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let path = code.files[file].path();
    let ixs = code
        .annotations
        .files
        .get(path)
        .cloned()
        .unwrap_or_default();
    annotation_elements(&ixs, code, None, window, cx)
}

fn render_notice(file: &DiffFile, cx: &App) -> AnyElement {
    let message = if !file.has_changes() {
        "No changes"
    } else if file.is_binary() {
        "Binary file changed"
    } else if !file.extended_headers().is_empty() {
        "No text changes in this patch"
    } else {
        "Empty file"
    };
    v_flex()
        .w_full()
        .px_3()
        .py_2()
        .gap_1()
        .text_xs()
        .text_color(cx.theme().muted_foreground)
        .children(
            file.extended_headers()
                .iter()
                .cloned()
                .map(|line| div().child(line)),
        )
        .child(div().text_sm().child(message.to_string()))
        .into_any_element()
}

fn render_gutter(
    file: usize,
    side: DiffSide,
    ix: Option<usize>,
    code: &CodePresentation,
    cx: &App,
) -> AnyElement {
    let hover = matches!(
        code.hover_highlight,
        DiffHoverHighlight::LineNumber | DiffHoverHighlight::Both
    );
    div()
        .id(if side == DiffSide::Original {
            "old-gutter"
        } else {
            "new-gutter"
        })
        .flex_shrink_0()
        .w(code.gutter_width)
        .pr_1()
        .when(hover, |this| {
            this.hover(|this| this.bg(cx.theme().list_hover))
        })
        .when_some(ix, |this, ix| {
            let position = code.position(file, side, ix);
            let down = code.state.clone();
            let moved = code.state.clone();
            let dragged = position.clone();
            this.child(
                div()
                    .id(("line", ix))
                    .test_support()
                    .w_full()
                    .h(code.row_height)
                    .px_1()
                    .flex()
                    .items_center()
                    .justify_end()
                    .text_size(code.font_size)
                    .text_color(cx.theme().muted_foreground)
                    .hover(|this| this.text_color(cx.theme().foreground))
                    .role(gpui_kit::accesskit::Role::Button)
                    .aria_label(
                        format!(
                            "Select {side} line {line}",
                            side = side_label(side),
                            line = position.line()
                        )
                        .to_string(),
                    )
                    .child(position.line().to_string())
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        down.update(cx, |state, cx| {
                            state.begin_line_selection(
                                position.clone(),
                                event.modifiers.shift,
                                window,
                                cx,
                            )
                        })
                    })
                    .on_mouse_move(move |event, _, cx| {
                        if event.pressed_button == Some(MouseButton::Left) {
                            moved.update(cx, |state, cx| {
                                state.drag_line_selection(dragged.clone(), cx)
                            })
                        }
                    }),
            )
        })
        .into_any_element()
}

fn side_label(side: DiffSide) -> &'static str {
    if side == DiffSide::Original {
        "Original"
    } else {
        "Modified"
    }
}

#[allow(clippy::too_many_arguments)]
fn render_cell(
    file: usize,
    side: DiffSide,
    ix: Option<usize>,
    other_ix: Option<usize>,
    changed: bool,
    code: Rc<CodePresentation>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let cell = v_flex()
        .w(code.column_width)
        .min_w_0()
        .flex_shrink_0()
        .when(side == DiffSide::Original, |this| {
            this.border_r_1().border_color(cx.theme().border)
        })
        .when(ix.is_none(), |this| {
            this.bg(cx.theme().muted.opacity(0.3))
                .child(div().h(code.row_height))
        });
    let Some(ix) = ix else {
        return cell.into_any_element();
    };
    cell.id((
        if side == DiffSide::Original {
            "old"
        } else {
            "new"
        },
        ix,
    ))
    .child(code_line(
        file,
        side,
        ix,
        changed,
        code.clone(),
        [Some((side, Some(ix))), None],
        window,
        cx,
    ))
    .children(line_extras(
        file, side, ix, other_ix, changed, &code, window, cx,
    ))
    .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_unified_cell(
    file: usize,
    side: DiffSide,
    ix: usize,
    pair: (Option<usize>, Option<usize>),
    changed: bool,
    code: Rc<CodePresentation>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (original, modified) = pair;
    let single_column = code.files[file].is_single_column();
    let counterpart = code.files[file].lines(side)[ix].counterpart();
    let other_ix = if side == DiffSide::Original {
        modified
    } else {
        original
    };
    let mut extras = line_extras(file, side, ix, counterpart, changed, &code, window, cx);
    if !changed && let Some(other_ix) = other_ix {
        extras.extend(line_annotations(
            file,
            side.other(),
            other_ix,
            &code,
            window,
            cx,
        ));
    }
    let gutters = unified_gutters(original, modified, single_column);
    v_flex()
        .w(if single_column {
            code.content_width
        } else {
            code.column_width
        })
        .id((
            if side == DiffSide::Original {
                "old"
            } else {
                "new"
            },
            ix,
        ))
        .child(code_line(
            file,
            side,
            ix,
            changed,
            code.clone(),
            gutters,
            window,
            cx,
        ))
        .children(extras)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn line_highlights(
    file: usize,
    side: DiffSide,
    ix: usize,
    changed: bool,
    selected: bool,
    status: Hsla,
    code: &CodePresentation,
    cx: &App,
) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    let line = &code.files[file].lines(side)[ix];
    let presentation = code.presentations.get(file).and_then(Option::as_ref);
    let mut highlights = match presentation {
        Some(presentation) => {
            presentation.syntax_highlights(line, side, ix, cx.theme().highlight_theme.as_ref())
        }
        None => Vec::new(),
    };
    if changed && let Some(presentation) = presentation {
        highlights.extend(presentation.inline_changes(line, side, ix).map(|range| {
            (
                range,
                HighlightStyle {
                    background_color: Some(status.opacity(0.3)),
                    ..Default::default()
                },
            )
        }));
    }
    if selected {
        highlights.push((
            0..line.display().len(),
            HighlightStyle {
                background_color: Some(cx.theme().selection),
                ..Default::default()
            },
        ));
    }
    if let Some(spans) = code.span_highlights.at(&code.position(file, side, ix)) {
        for span in spans {
            let range = line.display_range(span.span());
            if range.is_empty() {
                continue;
            }
            highlights.push((
                range,
                HighlightStyle {
                    background_color: Some(
                        span.background()
                            .unwrap_or_else(|| cx.theme().warning.opacity(0.5)),
                    ),
                    ..Default::default()
                },
            ));
        }
    }
    highlights
}

struct LineLook {
    status: Hsla,
    selected: bool,
    highlights: Vec<(std::ops::Range<usize>, HighlightStyle)>,
    text_side: DiffSide,
    text_ix: usize,
    description: String,
}

impl LineLook {
    fn resolve(
        file: usize,
        side: DiffSide,
        ix: usize,
        changed: bool,
        gutters: &Gutters,
        code: &CodePresentation,
        cx: &App,
    ) -> Self {
        let document = &code.files[file];
        let line = &document.lines(side)[ix];
        let status = if side == DiffSide::Original {
            cx.theme().danger
        } else {
            cx.theme().success
        };
        let selected = code.is_selected(file, side, ix)
            || (code.mode == DiffMode::Unified
                && !changed
                && gutters
                    .iter()
                    .flatten()
                    .any(|(side, ix)| ix.is_some_and(|ix| code.is_selected(file, *side, ix))));
        let (text_side, text_ix) = if code.mode == DiffMode::Unified
            && !changed
            && let Some((selected_file, selected_side, _)) =
                selection::selected_source_range(&code.selection, cx)
            && selected_file == file
            && selected_side != side
            && let Some(other_ix) = line.counterpart()
        {
            (selected_side, other_ix)
        } else {
            (side, ix)
        };
        Self {
            status,
            selected,
            highlights: line_highlights(file, side, ix, changed, selected, status, code, cx),
            text_side,
            text_ix,
            description: format!(
                "{} line {}{}",
                side_label(text_side),
                document.line_number(text_side, text_ix),
                match (changed, side) {
                    (false, _) => "",
                    (true, DiffSide::Original) => ", removed",
                    (true, DiffSide::Modified) => ", added",
                }
            ),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn code_line(
    file: usize,
    side: DiffSide,
    ix: usize,
    changed: bool,
    code: Rc<CodePresentation>,
    gutters: Gutters,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    if code.drawing == RowDrawing::Painted {
        return painted_line_with_marker(file, side, ix, changed, code, gutters, window, cx);
    }
    let document = &code.files[file];
    let LineLook {
        status,
        selected,
        highlights,
        text_side,
        text_ix,
        description,
    } = LineLook::resolve(file, side, ix, changed, &gutters, &code, cx);
    let position = code.position(file, text_side, text_ix);
    let source_line = &document.lines(text_side)[text_ix];
    let split_offset = code
        .split_offset
        .filter(|_| code.mode == DiffMode::Split && !document.is_single_column());
    let text = div().flex().flex_row().flex_shrink_0().children(
        source_line
            .chunk_ranges()
            .enumerate()
            .map(|(chunk_ix, range)| {
                CodeText::new(
                    ("code", chunk_ix).into(),
                    document.clone(),
                    file,
                    text_side,
                    text_ix,
                    range,
                    highlights.clone(),
                    code.selection.clone(),
                    code.geometry.clone(),
                )
            }),
    );
    let indent = div().w_2().flex_shrink_0();
    let hover_line = matches!(
        code.hover_highlight,
        DiffHoverHighlight::Line | DiffHoverHighlight::Both
    );
    let positions: Vec<_> = gutters
        .iter()
        .flatten()
        .filter_map(|(side, ix)| ix.map(|ix| code.position(file, *side, ix)))
        .collect();
    let marker_lane = code.gutter_marker_content.clone().map(|render| {
        let marker = positions
            .iter()
            .find_map(|position| code.gutter_markers.at(position));
        div()
            .id("marker-lane")
            .flex_shrink_0()
            .size(code.row_height)
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .when_some(marker, |this, marker| {
                this.child(render(marker, window, cx))
            })
    });
    let source = div()
        .id("source")
        .test_support()
        .flex_shrink_0()
        .when_some(split_offset, |this, offset| this.relative().left(-offset))
        .role(gpui_kit::accesskit::Role::Label)
        .aria_value(source_line.text().clone())
        .aria_description(description)
        .child(text);
    h_flex()
        .id("line-row")
        .group("diff-line")
        .relative()
        .w_full()
        .px_2()
        .h(code.row_height)
        .whitespace_nowrap()
        .font_family(cx.theme().mono_font_family.clone())
        .text_size(code.font_size)
        .line_height(code.row_height)
        .when(changed, |this| this.bg(status.opacity(0.12)))
        .when(selected, |this| this.bg(cx.theme().selection))
        .when(hover_line && !selected, |this| {
            this.hover(|this| this.bg(cx.theme().list_hover))
        })
        .when_some(code.on_line_hover.clone(), |this, handler| {
            let position = position.clone();
            this.on_hover(move |hovered, window, cx| {
                handler(hovered.then_some(&position), window, cx)
            })
        })
        .children(
            gutters
                .into_iter()
                .flatten()
                .map(|(side, ix)| render_gutter(file, side, ix, &code, cx)),
        )
        .children(marker_lane)
        .child(indent)
        .map(|this| {
            if split_offset.is_some() {
                this.child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .child(source),
                )
            } else {
                this.child(source)
            }
        })
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn painted_line_with_marker(
    file: usize,
    side: DiffSide,
    ix: usize,
    changed: bool,
    code: Rc<CodePresentation>,
    gutters: Gutters,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let gutters_width = code.gutter_width * gutters.iter().flatten().count() as f32;
    let marker = gutters
        .iter()
        .flatten()
        .find_map(|(side, ix)| code.marker_at(file, *side, (*ix)?))
        .zip(code.gutter_marker_content.as_ref())
        .map(|(marker, render)| render(marker, window, cx));
    let row_height = code.row_height;
    let cell = RowCell::Line(LineCell {
        side,
        ix,
        changed,
        gutters,
    });
    div()
        .id("line-row")
        .group("diff-line")
        .relative()
        .w_full()
        .h(row_height)
        .child(PaintedRow::new(code, file, &[cell]))
        .children(marker.map(|marker| {
            div()
                .absolute()
                .top_0()
                .left(window.rem_size() / 2. + gutters_width)
                .size(row_height)
                .flex()
                .items_center()
                .justify_center()
                .child(marker)
        }))
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn line_extras(
    file: usize,
    side: DiffSide,
    ix: usize,
    other_ix: Option<usize>,
    changed: bool,
    code: &CodePresentation,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let mut extras = Vec::new();
    let document = &code.files[file];
    let line = &document.lines(side)[ix];
    let ending = &document.source(side)[line.content_end()..line.source().end];
    let ending_only = changed && has_line_ending_change(document, side, ix, other_ix);
    if ending.is_empty() || ending_only {
        let label = if ending.is_empty() {
            "No newline at end of file".to_string()
        } else {
            format!("\\ {}", if ending == "\r\n" { "CRLF" } else { "LF" })
        };
        extras.push(
            div()
                .h_6()
                .px_3()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(label)
                .into_any_element(),
        );
    }
    extras.extend(line_annotations(file, side, ix, code, window, cx));
    extras
}

fn line_annotations(
    file: usize,
    side: DiffSide,
    ix: usize,
    code: &CodePresentation,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let position = code.position(file, side, ix);
    let ixs = code
        .annotations
        .lines
        .get(&position)
        .cloned()
        .unwrap_or_default();
    annotation_elements(&ixs, code, CardPlacement::resolve(code, cx), window, cx)
}

#[derive(Clone, Copy)]
struct CardPlacement {
    pin: Pixels,
    viewport: Pixels,
}

impl CardPlacement {
    fn resolve(code: &CodePresentation, cx: &App) -> Option<Self> {
        if code.mode != DiffMode::Unified {
            return None;
        }
        let state = code.state.read(cx);
        let viewport = state.viewport().width;
        (viewport > px(0.)).then(|| Self {
            pin: -state.horizontal_scroll().offset().x,
            viewport,
        })
    }
}

fn annotation_elements(
    ixs: &[usize],
    code: &CodePresentation,
    placement: Option<CardPlacement>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let Some(render) = &code.annotation_content else {
        return Vec::new();
    };
    ixs.iter()
        .map(|ix| {
            let annotation = &code.annotations.items[*ix];
            div()
                .id(annotation.id.clone())
                .map(|this| match placement {
                    Some(placement) => this.w(placement.viewport).ml(placement.pin),
                    None => this.w_full(),
                })
                .px_3()
                .py_3()
                .border_t_1()
                .border_b_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().muted.opacity(0.18))
                .child(render(annotation, window, cx))
                .into_any_element()
        })
        .collect()
}

fn has_line_ending_change(
    file: &DiffFile,
    side: DiffSide,
    ix: usize,
    counterpart: Option<usize>,
) -> bool {
    counterpart.is_some_and(|counterpart| {
        let other_side = side.other();
        let line = &file.lines(side)[ix];
        let other = &file.lines(other_side)[counterpart];
        line.text() == other.text()
            && file.source(side)[line.content_end()..line.source().end]
                != file.source(other_side)[other.content_end()..other.source().end]
    })
}

#[cfg(test)]
mod copy_tests;
#[cfg(test)]
mod decoration_tests;
#[cfg(test)]
mod header_tests;
#[cfg(test)]
mod newline_tests;
#[cfg(test)]
mod review_tests;
#[cfg(test)]
mod row_drawing_tests;
#[cfg(test)]
mod scroll_tests;
#[cfg(test)]
mod selection_tests;
#[cfg(test)]
mod test_app;
#[cfg(test)]
mod tests;
