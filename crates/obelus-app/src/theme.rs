use std::rc::Rc;

use gpui_kit::component::highlighter::{HighlightThemeStyle, ThemeStyle};
use gpui_kit::component::{Colorize, Theme, ThemeConfig, ThemeMode, ThemeRegistry};
use gpui_kit::{App, Hsla, Pixels, SharedString, px, rgb};
use serde_json::json;

const DARK_THEME_NAME: &str = "Obelus Dark";
const LIGHT_THEME_NAME: &str = "Obelus Light";
const BODY_FONT_SIZE: Pixels = px(14.);

const SURFACE_BASE: u32 = 0x1f1f1e;
const SURFACE_SUNKEN: u32 = 0x1a1918;
const SURFACE_RAISED: u32 = 0x262523;
const SURFACE_OVERLAY: u32 = 0x2f2d2b;
const SURFACE_HIGHLIGHT: u32 = 0x4a4745;
const BORDER: u32 = 0x36332f;
const MUTED_TEXT: u32 = 0xada9a5;

struct SyntaxPalette {
    keyword: u32,
    function: u32,
    type_name: u32,
    string: u32,
    string_escape: u32,
    constant: u32,
    attribute: u32,
    property: u32,
    comment: u32,
    doc_comment: u32,
    operator: u32,
    punctuation: u32,
}

const DARK_SYNTAX: SyntaxPalette = SyntaxPalette {
    keyword: 0xe48e6a,
    function: 0xe6c384,
    type_name: 0x86c1b9,
    string: 0xa8c77f,
    string_escape: 0xc8dc8c,
    constant: 0xc59fdb,
    attribute: 0xd58fb0,
    property: 0xa9bcd8,
    comment: 0x85807a,
    doc_comment: 0x9a9186,
    operator: 0xc9c2ba,
    punctuation: 0x8f8982,
};

const LIGHT_SYNTAX: SyntaxPalette = SyntaxPalette {
    keyword: 0xb04a23,
    function: 0x8a5a00,
    type_name: 0x1d7468,
    string: 0x4a7a1e,
    string_escape: 0x237a4c,
    constant: 0x7b3fa8,
    attribute: 0xa83467,
    property: 0x2b5a8c,
    comment: 0x77716a,
    doc_comment: 0x6b6358,
    operator: 0x57524c,
    punctuation: 0x7a746d,
};

pub fn install_themes(cx: &mut App) {
    let registry = ThemeRegistry::global(cx);
    let dark = Rc::new(dark_theme(registry.default_dark_theme()));
    let light = Rc::new(light_theme(registry.default_light_theme()));
    Theme::update(cx, |theme| {
        theme.dark_theme = dark;
        theme.light_theme = light;
    });
    let mode = Theme::global(cx).mode;
    Theme::change(mode, None, cx);
}

pub fn change_mode(mode: ThemeMode, cx: &mut App) {
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        theme.font_size = BODY_FONT_SIZE;
        fill_success_and_danger_buttons_in_light_mode(theme);
    });
}

fn fill_success_and_danger_buttons_in_light_mode(theme: &mut Theme) {
    if theme.is_dark() {
        return;
    }
    let success = theme.success.darken(0.35);
    theme.button_success = success;
    theme.button_success_hover = success.darken(0.15);
    theme.button_success_active = success.darken(0.3);
    theme.button_success_foreground = theme.success_foreground;
    let danger = theme.danger.darken(0.2);
    theme.button_danger = danger;
    theme.button_danger_hover = danger.darken(0.15);
    theme.button_danger_active = danger.darken(0.3);
    theme.button_danger_foreground = theme.danger_foreground;
}

fn dark_theme(registered_dark: &ThemeConfig) -> ThemeConfig {
    let mut theme = registered_dark.clone();
    theme.name = DARK_THEME_NAME.into();
    let colors = &mut theme.colors;
    colors.background = hex(SURFACE_BASE);
    colors.accordion = hex(SURFACE_BASE);
    colors.group_box = hex(SURFACE_BASE);
    colors.list = hex(SURFACE_BASE);
    colors.table = hex(SURFACE_BASE);
    colors.tab_active = hex(SURFACE_BASE);
    colors.slider_thumb = hex(SURFACE_BASE);
    colors.sidebar = hex(SURFACE_SUNKEN);
    colors.sidebar_primary_foreground = hex(SURFACE_SUNKEN);
    colors.title_bar = hex(SURFACE_RAISED);
    colors.status_bar = hex(SURFACE_RAISED);
    colors.tab_bar = hex(SURFACE_RAISED);
    colors.tab_bar_segmented = hex(SURFACE_RAISED);
    colors.skeleton = hex(SURFACE_RAISED);
    colors.description_list_label = hex(SURFACE_RAISED);
    colors.secondary_active = hex(SURFACE_RAISED);
    colors.muted = hex(SURFACE_OVERLAY);
    colors.accent = hex(SURFACE_OVERLAY);
    colors.secondary = hex(SURFACE_OVERLAY);
    colors.popover = hex(SURFACE_OVERLAY);
    colors.sidebar_accent = hex(SURFACE_OVERLAY);
    colors.secondary_hover = hex(SURFACE_HIGHLIGHT);
    colors.switch = hex(SURFACE_HIGHLIGHT);
    colors.border = hex(BORDER);
    colors.input = hex(BORDER);
    colors.sidebar_border = hex(BORDER);
    colors.title_bar_border = hex(BORDER);
    colors.status_bar_border = hex(BORDER);
    colors.window_border = hex(BORDER);
    colors.muted_foreground = hex(MUTED_TEXT);
    let highlight = theme
        .highlight
        .get_or_insert_with(HighlightThemeStyle::default);
    highlight.editor_background = Some(hsla(SURFACE_BASE));
    highlight.editor_active_line = Some(hsla(SURFACE_RAISED));
    paint_syntax(&mut theme, &DARK_SYNTAX);
    theme
}

fn light_theme(registered_light: &ThemeConfig) -> ThemeConfig {
    let mut theme = registered_light.clone();
    theme.name = LIGHT_THEME_NAME.into();
    paint_syntax(&mut theme, &LIGHT_SYNTAX);
    theme
}

fn paint_syntax(theme: &mut ThemeConfig, palette: &SyntaxPalette) {
    let syntax = &mut theme
        .highlight
        .get_or_insert_with(HighlightThemeStyle::default)
        .syntax;
    syntax.keyword = colored(palette.keyword);
    syntax.tag = colored(palette.keyword);
    syntax.variable_special = italic(palette.keyword);
    syntax.function = colored(palette.function);
    syntax.title = semibold(palette.function);
    syntax.type_ = colored(palette.type_name);
    syntax.constructor = colored(palette.type_name);
    syntax.enum_ = colored(palette.type_name);
    syntax.variant = colored(palette.type_name);
    syntax.string = colored(palette.string);
    syntax.text_literal = colored(palette.string);
    syntax.text_code_span = colored(palette.string);
    syntax.string_escape = colored(palette.string_escape);
    syntax.string_regex = colored(palette.string_escape);
    syntax.string_special = colored(palette.string_escape);
    syntax.string_special_symbol = colored(palette.string_escape);
    syntax.number = colored(palette.constant);
    syntax.boolean = colored(palette.constant);
    syntax.constant = colored(palette.constant);
    syntax.attribute = colored(palette.attribute);
    syntax.preproc = colored(palette.attribute);
    syntax.label = colored(palette.attribute);
    syntax.property = colored(palette.property);
    syntax.comment = italic(palette.comment);
    syntax.comment_doc = italic(palette.doc_comment);
    syntax.operator = colored(palette.operator);
    syntax.punctuation = colored(palette.punctuation);
    syntax.punctuation_bracket = colored(palette.punctuation);
    syntax.punctuation_delimiter = colored(palette.punctuation);
    syntax.punctuation_special = colored(palette.punctuation);
    syntax.punctuation_list_marker = colored(palette.punctuation);
    syntax.tag_doctype = colored(palette.punctuation);
    syntax.link_text = colored(palette.property);
    syntax.link_uri = italic(palette.comment);
}

fn colored(color: u32) -> Option<ThemeStyle> {
    syntax_style(json!({ "color": hex(color) }))
}

fn italic(color: u32) -> Option<ThemeStyle> {
    syntax_style(json!({ "color": hex(color), "font_style": "italic" }))
}

fn semibold(color: u32) -> Option<ThemeStyle> {
    syntax_style(json!({ "color": hex(color), "font_weight": 600 }))
}

fn syntax_style(style: serde_json::Value) -> Option<ThemeStyle> {
    serde_json::from_value(style)
        .inspect_err(|error| tracing::warn!(%error, "a syntax style did not parse"))
        .ok()
}

fn hex(color: u32) -> Option<SharedString> {
    Some(format!("#{color:06x}").into())
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;
    use gpui_kit::component::ActiveTheme;

    use super::*;

    fn start(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_themes(cx);
        });
    }

    fn theme_in(mode: ThemeMode, cx: &mut TestAppContext) -> Theme {
        cx.update(|cx| change_mode(mode, cx));
        cx.run_until_parked();
        cx.update(|cx| cx.theme().clone())
    }

    #[gpui_kit::test]
    fn dark_mode_lays_warm_greys_from_sidebar_to_cards(cx: &mut TestAppContext) {
        start(cx);
        let theme = theme_in(ThemeMode::Dark, cx);
        assert_eq!(theme.sidebar, hsla(SURFACE_SUNKEN));
        assert_eq!(theme.background, hsla(SURFACE_BASE));
        assert_eq!(theme.muted, hsla(SURFACE_OVERLAY));
        assert_eq!(theme.border, hsla(BORDER));
        assert_eq!(theme.muted_foreground, hsla(MUTED_TEXT));
        assert_eq!(
            theme.highlight_theme.style.editor_background,
            Some(hsla(SURFACE_BASE))
        );
    }

    #[gpui_kit::test]
    fn dark_surfaces_lighten_from_sidebar_to_window_to_bars_to_cards(cx: &mut TestAppContext) {
        start(cx);
        let theme = theme_in(ThemeMode::Dark, cx);
        let lightness = [
            theme.sidebar,
            theme.background,
            theme.title_bar,
            theme.muted,
        ]
        .map(|c| c.l);
        assert!(
            lightness.is_sorted_by(|darker, lighter| darker < lighter),
            "{lightness:?}"
        );
    }

    #[gpui_kit::test]
    fn installing_while_already_dark_applies_the_dark_surfaces_at_once(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            change_mode(ThemeMode::Dark, cx);
            install_themes(cx);
        });
        cx.run_until_parked();
        assert_eq!(cx.update(|cx| cx.theme().background), hsla(SURFACE_BASE));
    }

    #[gpui_kit::test]
    fn the_dark_surfaces_survive_a_change_to_the_theme_registry(cx: &mut TestAppContext) {
        start(cx);
        theme_in(ThemeMode::Dark, cx);
        cx.update(|cx| {
            ThemeRegistry::global_mut(cx);
        });
        cx.run_until_parked();
        assert_eq!(cx.update(|cx| cx.theme().background), hsla(SURFACE_BASE));
    }

    #[gpui_kit::test]
    fn the_syntax_palette_survives_a_change_to_the_theme_registry(cx: &mut TestAppContext) {
        start(cx);
        for (mode, palette) in MODE_PALETTES {
            theme_in(mode, cx);
            cx.update(|cx| {
                ThemeRegistry::global_mut(cx);
            });
            cx.run_until_parked();
            let theme = cx.update(|cx| cx.theme().clone());
            assert_eq!(
                highlight_color(&theme, "keyword"),
                hsla(palette.keyword),
                "{mode:?}"
            );
        }
    }

    fn highlight_color(theme: &Theme, name: &str) -> Hsla {
        theme
            .highlight_theme
            .style(name)
            .and_then(|style| style.color)
            .unwrap_or_else(|| panic!("{name} has no colour"))
    }

    type PaletteRole = fn(&SyntaxPalette) -> u32;

    const HIGHLIGHT_NAME_ROLES: [(&str, PaletteRole); 34] = [
        ("keyword", |p| p.keyword),
        ("tag", |p| p.keyword),
        ("variable.special", |p| p.keyword),
        ("function", |p| p.function),
        ("title", |p| p.function),
        ("type", |p| p.type_name),
        ("constructor", |p| p.type_name),
        ("enum", |p| p.type_name),
        ("variant", |p| p.type_name),
        ("string", |p| p.string),
        ("text.literal", |p| p.string),
        ("text.code.span", |p| p.string),
        ("string.escape", |p| p.string_escape),
        ("string.regex", |p| p.string_escape),
        ("string.special", |p| p.string_escape),
        ("string.special.symbol", |p| p.string_escape),
        ("number", |p| p.constant),
        ("boolean", |p| p.constant),
        ("constant", |p| p.constant),
        ("attribute", |p| p.attribute),
        ("preproc", |p| p.attribute),
        ("label", |p| p.attribute),
        ("property", |p| p.property),
        ("link_text", |p| p.property),
        ("comment", |p| p.comment),
        ("comment.doc", |p| p.doc_comment),
        ("link_uri", |p| p.comment),
        ("operator", |p| p.operator),
        ("punctuation", |p| p.punctuation),
        ("punctuation.bracket", |p| p.punctuation),
        ("punctuation.delimiter", |p| p.punctuation),
        ("punctuation.special", |p| p.punctuation),
        ("punctuation.list_marker", |p| p.punctuation),
        ("tag.doctype", |p| p.punctuation),
    ];

    const MODE_PALETTES: [(ThemeMode, &SyntaxPalette); 2] = [
        (ThemeMode::Dark, &DARK_SYNTAX),
        (ThemeMode::Light, &LIGHT_SYNTAX),
    ];

    #[gpui_kit::test]
    fn each_highlight_name_takes_its_palette_colour_in_both_modes(cx: &mut TestAppContext) {
        start(cx);
        for (mode, palette) in MODE_PALETTES {
            let theme = theme_in(mode, cx);
            for (name, role) in HIGHLIGHT_NAME_ROLES {
                assert_eq!(
                    highlight_color(&theme, name),
                    hsla(role(palette)),
                    "{name} in {mode:?}"
                );
            }
        }
    }

    #[test]
    fn each_syntax_palette_gives_the_main_roles_their_own_hue() {
        let main_roles: [(&str, PaletteRole); 8] = [
            ("keyword", |p| p.keyword),
            ("function", |p| p.function),
            ("type_name", |p| p.type_name),
            ("string", |p| p.string),
            ("constant", |p| p.constant),
            ("attribute", |p| p.attribute),
            ("property", |p| p.property),
            ("comment", |p| p.comment),
        ];
        for (mode, palette) in MODE_PALETTES {
            for (ix, (role, color)) in main_roles.iter().enumerate() {
                for (other, other_color) in &main_roles[ix + 1..] {
                    assert_ne!(
                        color(palette),
                        other_color(palette),
                        "{role} and {other} share a hue in {mode:?}"
                    );
                }
            }
        }
    }

    #[gpui_kit::test]
    fn comments_are_italic_and_titles_semibold_in_both_modes(cx: &mut TestAppContext) {
        start(cx);
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let theme = theme_in(mode, cx);
            for name in ["comment", "comment.doc"] {
                let style = theme.highlight_theme.style(name);
                assert_eq!(
                    style.and_then(|style| style.font_style),
                    Some(gpui_kit::FontStyle::Italic),
                    "{name} in {mode:?}"
                );
            }
            assert_eq!(
                theme
                    .highlight_theme
                    .style("title")
                    .and_then(|style| style.font_weight),
                Some(gpui_kit::FontWeight::SEMIBOLD),
                "title in {mode:?}"
            );
        }
    }

    #[gpui_kit::test]
    fn light_mode_keeps_the_registered_light_surfaces(cx: &mut TestAppContext) {
        start(cx);
        let theme = theme_in(ThemeMode::Light, cx);
        let registered = cx.update(|cx| {
            let mut registered = Theme::default();
            registered.apply_config(ThemeRegistry::global(cx).default_light_theme());
            registered
        });
        assert_eq!(theme.background, registered.background);
        assert_eq!(theme.sidebar, registered.sidebar);
        assert_eq!(theme.muted, registered.muted);
    }
}
