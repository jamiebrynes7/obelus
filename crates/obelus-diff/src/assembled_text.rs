use std::{collections::HashMap, ops::Range, rc::Rc};

use gpui_kit::{
    Bounds, Font, FontId, GlyphId, HighlightStyle, Hsla, Pixels, Point, SharedString, TextRun,
    Window, fill, point, px, size,
};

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
}

const MOST_PIECES: usize = 100_000;

#[derive(Clone)]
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
    width: Pixels,
    ascent: Pixels,
    descent: Pixels,
    font_size: Pixels,
    len: usize,
}

#[derive(Clone, PartialEq)]
struct Paint {
    font: FontId,
    color: Hsla,
    background: Option<Hsla>,
}

impl ShapedPieces {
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
        let mut assembled = AssembledText {
            glyphs: Vec::with_capacity(text.len()),
            backgrounds: Vec::new(),
            width: px(0.),
            ascent: px(0.),
            descent: px(0.),
            font_size: base.size,
            len: text.len(),
        };
        let reorders = text.chars().any(may_reorder);
        for (range, paint, font) in &runs {
            let run_text = &text[range.clone()];
            let start = assembled.width;
            if reorders {
                let piece = shape(run_text, font, base.size, window);
                assembled.push(&piece, range.start, run_text, paint.color);
            } else {
                for word in words(run_text) {
                    let piece = self.piece(&run_text[word.clone()], paint.font, font, base, window);
                    assembled.push(
                        &piece,
                        range.start + word.start,
                        &run_text[word],
                        paint.color,
                    );
                }
            }
            if let Some(color) = paint.background {
                assembled.push_background(start..assembled.width, color);
            }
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
    let mut color = style
        .color
        .map_or(base.color, |color| base.color.blend(color));
    if let Some(factor) = style.fade_out {
        color.fade_out(factor);
    }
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
        color,
        background: style.background_color,
    };
    (paint, font)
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

pub(crate) fn words(text: &str) -> Vec<Range<usize>> {
    let bytes = text.as_bytes();
    let mut words = Vec::new();
    let mut start = 0;
    while start < bytes.len() {
        let token = bytes[start..]
            .iter()
            .position(|byte| *byte == b' ')
            .map_or(bytes.len(), |blank| start + blank);
        if token == start {
            words.push(start..start + 1);
            start += 1;
            continue;
        }
        if !text[start..token].is_ascii() {
            words.push(start..token);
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
                words.push(start..end);
            } else {
                while end < token && class_of(bytes[end]) != CharacterClass::Symbol {
                    end += 1;
                }
                if bytes[start..end].iter().all(u8::is_ascii_digit) {
                    words.extend((start..end).map(|digit| digit..digit + 1));
                } else {
                    words.push(start..end);
                }
            }
            start = end;
        }
    }
    words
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

    fn push_background(&mut self, span: Range<Pixels>, color: Hsla) {
        match self.backgrounds.last_mut() {
            Some((last, last_color)) if *last_color == color && last.end == span.start => {
                last.end = span.end
            }
            _ => self.backgrounds.push((span, color)),
        }
    }

    pub(crate) fn width(&self) -> Pixels {
        self.width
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
    ) -> gpui_kit::Result<()> {
        let baseline = point(
            origin.x,
            origin.y + (line_height - self.ascent - self.descent) / 2. + self.ascent,
        );
        let visible = window.content_mask().bounds;
        let reach = self.font_size * 4.;
        for text_glyph in &self.glyphs {
            if text_glyph.is_blank {
                continue;
            }
            let glyph = &text_glyph.glyph;
            let at = baseline + glyph.offset;
            if at.x > visible.right() || at.x + reach < visible.left() {
                continue;
            }
            if glyph.is_emoji {
                window.paint_emoji(at, glyph.font, glyph.id, self.font_size)?;
            } else {
                window.paint_glyph(
                    at,
                    glyph.font,
                    glyph.id,
                    self.font_size,
                    recolor.unwrap_or(text_glyph.color),
                )?;
            }
        }
        Ok(())
    }

    pub(crate) fn index_for_x(&self, x: Pixels) -> Result<usize, usize> {
        if x < px(0.) {
            return Err(0);
        }
        if x >= self.width {
            return Err(self.len);
        }
        Ok(self
            .glyphs
            .iter()
            .rev()
            .find(|text_glyph| text_glyph.glyph.offset.x <= x)
            .map_or(0, |text_glyph| text_glyph.glyph.index))
    }
}

#[cfg(test)]
mod tests {
    use super::words;

    fn split(text: &str) -> Vec<&str> {
        words(text).into_iter().map(|word| &text[word]).collect()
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
}
