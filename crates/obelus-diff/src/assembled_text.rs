use std::{collections::HashMap, mem, ops::Range, rc::Rc};

use gpui_kit::{
    Bounds, Font, FontId, GlyphId, HighlightStyle, Hsla, Pixels, Point, SharedString,
    StrikethroughStyle, TextRun, UnderlineStyle, Window, fill, point, px, size,
};

use super::painted_row::LineId;

#[derive(Clone, Copy, Debug, PartialEq)]
struct PieceGlyph {
    font: FontId,
    id: GlyphId,
    offset: Point<Pixels>,
    index: usize,
    is_emoji: bool,
}

struct Piece {
    glyphs: Vec<PieceGlyph>,
    width: Pixels,
    ascent: Pixels,
    descent: Pixels,
}

#[derive(Default)]
pub(crate) struct ShapedPieces {
    by_font: HashMap<(FontId, u32), HashMap<SharedString, Rc<Piece>>>,
    count: usize,
    lines: HashMap<LineId, KeptLine>,
    lines_last_frame: HashMap<LineId, KeptLine>,
}

type Highlights = Vec<(Range<usize>, HighlightStyle)>;

struct KeptLine {
    text: SharedString,
    highlights: Highlights,
    base: CodeFont,
    assembled: Rc<AssembledText>,
}

impl KeptLine {
    fn shows(&self, text: &SharedString, highlights: &Highlights, base: &CodeFont) -> bool {
        self.text == *text && self.base == *base && self.highlights == *highlights
    }
}

const MOST_PIECES: usize = 100_000;
const UNDERLINE_DROP: f32 = 0.618;

#[derive(Clone, PartialEq)]
pub(crate) struct CodeFont {
    pub font: Font,
    pub size: Pixels,
    pub color: Hsla,
}

struct TextGlyph {
    glyph: PieceGlyph,
    color: Hsla,
    is_blank: bool,
}

pub(crate) struct AssembledText {
    glyphs: Vec<TextGlyph>,
    backgrounds: Vec<(Range<Pixels>, Hsla)>,
    underlines: Vec<(Range<Pixels>, UnderlineStyle)>,
    strikethroughs: Vec<(Range<Pixels>, StrikethroughStyle)>,
    width: Pixels,
    ascent: Pixels,
    descent: Pixels,
    base: CodeFont,
    len: usize,
    reorders: bool,
}

#[derive(Clone, PartialEq)]
struct Paint {
    font: FontId,
    color: Hsla,
}

impl ShapedPieces {
    pub(crate) fn begin_frame(&mut self) {
        self.lines_last_frame = mem::take(&mut self.lines);
    }

    pub(crate) fn assemble_line(
        &mut self,
        line: LineId,
        text: &SharedString,
        highlights: Highlights,
        base: CodeFont,
        window: &Window,
    ) -> Rc<AssembledText> {
        let kept = self
            .lines
            .remove(&line)
            .or_else(|| self.lines_last_frame.remove(&line))
            .filter(|kept| kept.shows(text, &highlights, &base))
            .unwrap_or_else(|| KeptLine {
                assembled: Rc::new(self.assemble(text, &highlights, &base, window)),
                text: text.clone(),
                highlights,
                base,
            });
        let assembled = kept.assembled.clone();
        self.lines.insert(line, kept);
        assembled
    }

    pub(crate) fn assemble(
        &mut self,
        text: &SharedString,
        highlights: &[(Range<usize>, HighlightStyle)],
        base: &CodeFont,
        window: &Window,
    ) -> AssembledText {
        let base_font = window.text_system().resolve_font(&base.font);
        let mut runs: Vec<(Range<usize>, Paint, Font)> =
            Vec::with_capacity(highlights.len().max(1));
        for (range, style) in highlights {
            let (paint, font) = paint_of(style, base, base_font, window);
            match runs.last_mut() {
                Some((last, last_paint, _)) if *last_paint == paint => last.end = range.end,
                _ => runs.push((range.clone(), paint, font)),
            }
        }
        let reorders = text.chars().any(may_reorder);
        let mut assembled = AssembledText {
            glyphs: Vec::with_capacity(text.len()),
            backgrounds: Vec::new(),
            underlines: Vec::new(),
            strikethroughs: Vec::new(),
            width: px(0.),
            ascent: px(0.),
            descent: px(0.),
            base: base.clone(),
            len: text.len(),
            reorders,
        };
        for (range, paint, font) in &runs {
            let run_text = &text[range.clone()];
            if reorders {
                let piece = shape(run_text, font, base.size, window);
                assembled.push(&piece, range.start, run_text, paint.color);
            } else {
                for word in piece_ranges(run_text) {
                    let piece = self.piece(&run_text[word.clone()], paint.font, font, base, window);
                    assembled.push(
                        &piece,
                        range.start + word.start,
                        &run_text[word],
                        paint.color,
                    );
                }
            }
        }
        for (range, style) in highlights {
            assembled.decorate(range, style);
        }
        assembled
    }

    fn piece(
        &mut self,
        text: &str,
        font_id: FontId,
        font: &Font,
        base: &CodeFont,
        window: &Window,
    ) -> Rc<Piece> {
        let key = (font_id, f32::from(base.size).to_bits());
        if let Some(piece) = self.by_font.get(&key).and_then(|pieces| pieces.get(text)) {
            return piece.clone();
        }
        if self.count >= MOST_PIECES {
            self.by_font.clear();
            self.count = 0;
        }
        let piece = Rc::new(shape(text, font, base.size, window));
        self.count += 1;
        self.by_font
            .entry(key)
            .or_default()
            .insert(SharedString::from(text.to_owned()), piece.clone());
        piece
    }
}

fn paint_of(
    style: &HighlightStyle,
    base: &CodeFont,
    base_font: FontId,
    window: &Window,
) -> (Paint, Font) {
    let mut font = base.font.clone();
    font.weight = style.font_weight.unwrap_or(font.weight);
    font.style = style.font_style.unwrap_or(font.style);
    let font_id = if font == base.font {
        base_font
    } else {
        window.text_system().resolve_font(&font)
    };
    let paint = Paint {
        font: font_id,
        color: color_of(style, base),
    };
    (paint, font)
}

fn color_of(style: &HighlightStyle, base: &CodeFont) -> Hsla {
    let mut color = style
        .color
        .map_or(base.color, |color| base.color.blend(color));
    if let Some(factor) = style.fade_out {
        color.fade_out(factor);
    }
    color
}

fn shape(text: &str, font: &Font, font_size: Pixels, window: &Window) -> Piece {
    let run = TextRun {
        len: text.len(),
        font: font.clone(),
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let layout = window
        .text_system()
        .layout_line(text, font_size, &[run], None);
    Piece {
        glyphs: layout
            .runs
            .iter()
            .flat_map(|run| {
                run.glyphs.iter().map(|glyph| PieceGlyph {
                    font: run.font_id,
                    id: glyph.id,
                    offset: glyph.position,
                    index: glyph.index,
                    is_emoji: glyph.is_emoji,
                })
            })
            .collect(),
        width: layout.width,
        ascent: layout.ascent,
        descent: layout.descent,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum CharacterClass {
    Blank,
    Digit,
    Word,
    Symbol,
}

fn class_of(byte: u8) -> CharacterClass {
    match byte {
        b' ' => CharacterClass::Blank,
        b'0'..=b'9' => CharacterClass::Digit,
        b'a'..=b'z' | b'A'..=b'Z' | b'_' => CharacterClass::Word,
        _ => CharacterClass::Symbol,
    }
}

pub(crate) fn piece_ranges(text: &str) -> Vec<Range<usize>> {
    let bytes = text.as_bytes();
    let mut pieces = Vec::new();
    let mut start = 0;
    while start < bytes.len() {
        let token = bytes[start..]
            .iter()
            .position(|byte| *byte == b' ')
            .map_or(bytes.len(), |blank| start + blank);
        if token == start {
            pieces.push(start..start + 1);
            start += 1;
            continue;
        }
        if !text[start..token].is_ascii() {
            pieces.push(start..token);
            start = token;
            continue;
        }
        while start < token {
            let first = class_of(bytes[start]);
            let mut end = start + 1;
            if first == CharacterClass::Symbol {
                while end < token && class_of(bytes[end]) == CharacterClass::Symbol {
                    end += 1;
                }
                pieces.push(start..end);
            } else {
                while end < token && class_of(bytes[end]) != CharacterClass::Symbol {
                    end += 1;
                }
                if bytes[start..end].iter().all(u8::is_ascii_digit) {
                    pieces.extend((start..end).map(|digit| digit..digit + 1));
                } else {
                    pieces.push(start..end);
                }
            }
            start = end;
        }
    }
    pieces
}

fn may_reorder(character: char) -> bool {
    matches!(character,
        '\u{0590}'..='\u{08FF}'
        | '\u{200E}'..='\u{200F}'
        | '\u{202A}'..='\u{202E}'
        | '\u{2066}'..='\u{2069}'
        | '\u{FB1D}'..='\u{FDFF}'
        | '\u{FE70}'..='\u{FEFC}'
        | '\u{10800}'..='\u{10FFF}'
        | '\u{1E800}'..='\u{1EFFF}')
}

fn push_span<S: PartialEq>(spans: &mut Vec<(Range<Pixels>, S)>, span: Range<Pixels>, style: S) {
    match spans.last_mut() {
        Some((last, last_style)) if *last_style == style && last.end == span.start => {
            last.end = span.end
        }
        _ => spans.push((span, style)),
    }
}

impl AssembledText {
    fn push(&mut self, piece: &Piece, start: usize, text: &str, color: Hsla) {
        let x = self.width;
        self.glyphs
            .extend(piece.glyphs.iter().map(|glyph| TextGlyph {
                glyph: PieceGlyph {
                    offset: point(x + glyph.offset.x, glyph.offset.y),
                    index: start + glyph.index,
                    ..*glyph
                },
                color,
                is_blank: text.as_bytes().get(glyph.index) == Some(&b' '),
            }));
        self.width += piece.width;
        self.ascent = self.ascent.max(piece.ascent);
        self.descent = self.descent.max(piece.descent);
    }

    fn decorate(&mut self, range: &Range<usize>, style: &HighlightStyle) {
        if style.background_color.is_none()
            && style.underline.is_none()
            && style.strikethrough.is_none()
        {
            return;
        }
        let color = color_of(style, &self.base);
        for span in self.spans_of(range) {
            if let Some(background) = style.background_color {
                push_span(&mut self.backgrounds, span.clone(), background);
            }
            if let Some(mut underline) = style.underline {
                underline.color.get_or_insert(color);
                push_span(&mut self.underlines, span.clone(), underline);
            }
            if let Some(mut strikethrough) = style.strikethrough {
                strikethrough.color.get_or_insert(color);
                push_span(&mut self.strikethroughs, span, strikethrough);
            }
        }
    }

    fn spans_of(&self, range: &Range<usize>) -> Vec<Range<Pixels>> {
        if !self.reorders {
            return vec![self.span_of(range)];
        }
        let ends = self
            .glyphs
            .iter()
            .skip(1)
            .map(|text_glyph| text_glyph.glyph.offset.x)
            .chain([self.width]);
        let mut spans = Vec::new();
        for (text_glyph, end) in self.glyphs.iter().zip(ends) {
            if range.contains(&text_glyph.glyph.index) {
                push_span(&mut spans, text_glyph.glyph.offset.x..end, ());
            }
        }
        spans.into_iter().map(|(span, ())| span).collect()
    }

    pub(crate) fn span_of(&self, range: &Range<usize>) -> Range<Pixels> {
        self.x_at(range.start)..self.x_at(range.end)
    }

    pub(crate) fn reorders(&self) -> bool {
        self.reorders
    }

    fn x_at(&self, index: usize) -> Pixels {
        let glyph = self.glyphs.get(
            self.glyphs
                .partition_point(|text_glyph| text_glyph.glyph.index < index),
        );
        glyph.map_or(self.width, |text_glyph| text_glyph.glyph.offset.x)
    }

    pub(crate) fn base(&self) -> &CodeFont {
        &self.base
    }

    pub(crate) fn width(&self) -> Pixels {
        self.width
    }

    #[cfg(test)]
    pub(crate) fn background_colors(&self) -> impl Iterator<Item = Hsla> + '_ {
        self.backgrounds.iter().map(|(_, color)| *color)
    }

    pub(crate) fn paint_backgrounds(
        &self,
        origin: Point<Pixels>,
        line_height: Pixels,
        window: &mut Window,
    ) {
        for (span, color) in &self.backgrounds {
            window.paint_quad(fill(
                Bounds::new(
                    point(origin.x + span.start, origin.y),
                    size(span.end - span.start, line_height),
                ),
                *color,
            ));
        }
    }

    pub(crate) fn paint_glyphs(
        &self,
        origin: Point<Pixels>,
        line_height: Pixels,
        recolor: Option<Hsla>,
        window: &mut Window,
    ) {
        let top = origin.y + (line_height - self.ascent - self.descent) / 2.;
        let baseline = point(origin.x, top + self.ascent);
        let visible = window.content_mask().bounds;
        let font_size = self.base.size;
        let reach = font_size * 4.;
        for (span, style) in &self.underlines {
            let start = point(
                origin.x + span.start,
                baseline.y + self.descent * UNDERLINE_DROP,
            );
            window.paint_underline(start, span.end - span.start, style);
        }
        for (span, style) in &self.strikethroughs {
            let start = point(
                origin.x + span.start,
                origin.y + (self.ascent * 0.5 + baseline.y - origin.y) * 0.5,
            );
            window.paint_strikethrough(start, span.end - span.start, style);
        }
        for text_glyph in &self.glyphs {
            if text_glyph.is_blank {
                continue;
            }
            let glyph = &text_glyph.glyph;
            let at = baseline + glyph.offset;
            if at.x > visible.right() || at.x + reach < visible.left() {
                continue;
            }
            let painted = if glyph.is_emoji {
                window.paint_emoji(at, glyph.font, glyph.id, font_size)
            } else {
                let color = recolor.unwrap_or(text_glyph.color);
                window.paint_glyph(at, glyph.font, glyph.id, font_size, color)
            };
            if let Err(error) = painted {
                tracing::error!(%error, "failed to paint a glyph of a code line");
            }
        }
    }

    pub(crate) fn nearest_index(&self, x: Pixels) -> usize {
        if x >= self.width {
            return self.len;
        }
        self.glyphs
            .iter()
            .rev()
            .find(|text_glyph| text_glyph.glyph.offset.x <= x)
            .map_or(0, |text_glyph| text_glyph.glyph.index)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Font, HighlightStyle, TestAppContext, UnderlineStyle, black, px, red};

    use super::{CodeFont, ShapedPieces, piece_ranges};

    fn split(text: &str) -> Vec<&str> {
        piece_ranges(text)
            .into_iter()
            .map(|piece| &text[piece])
            .collect()
    }

    #[test]
    fn symbols_stay_together_so_their_ligatures_form() {
        assert_eq!(
            split("a->b  x != 0x1f;"),
            ["a", "->", "b", " ", " ", "x", " ", "!=", " ", "0x1f", ";"]
        );
    }

    #[test]
    fn numbers_come_apart_and_other_scripts_stay_whole() {
        assert_eq!(split("120 v2"), ["1", "2", "0", " ", "v2"]);
        assert_eq!(split("naïve::x y"), ["naïve::x", " ", "y"]);
        assert!(split("").is_empty());
    }

    #[gpui_kit::test]
    fn decorating_part_of_a_ligature_neither_reshapes_nor_moves_it(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        cx.update(|window, _| {
            let base = CodeFont {
                font: Font::default(),
                size: px(14.),
                color: black(),
            };
            let text = "a->b".into();
            let mut pieces = ShapedPieces::default();
            let plain = pieces.assemble(&text, &[(0..4, HighlightStyle::default())], &base, window);
            let shaped = pieces.count;

            let decorated = HighlightStyle {
                background_color: Some(red()),
                underline: Some(UnderlineStyle::default()),
                ..Default::default()
            };
            let highlights = [
                (0..1, HighlightStyle::default()),
                (1..2, decorated),
                (2..4, HighlightStyle::default()),
            ];
            let marked = pieces.assemble(&text, &highlights, &base, window);

            assert_eq!(pieces.count, shaped);
            assert_eq!(marked.width(), plain.width());
            let dash = marked.x_at(1)..marked.x_at(2);
            assert_eq!(marked.backgrounds, [(dash.clone(), red())]);
            assert_eq!(marked.underlines[0].0, dash);
            assert_eq!(marked.underlines[0].1.color, Some(black()));
        });
    }
}
