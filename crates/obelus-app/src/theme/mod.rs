mod fonts;
mod obelus;
mod palette;
mod slots;

use std::rc::Rc;

use anyhow::Result;
use gpui_kit::component::{ActiveTheme, Theme, ThemeMode, ThemeRegistry};
use gpui_kit::{App, Global};

pub use obelus::OBELUS;
pub use palette::{ColourRoles, Palette, StatusButtons};

struct ActivePalette(&'static Palette);

impl Global for ActivePalette {}

pub fn install(cx: &mut App) -> Result<()> {
    fonts::register_bundled_fonts(cx)?;
    install_palette(&OBELUS, cx);
    Ok(())
}

fn install_palette(palette: &'static Palette, cx: &mut App) {
    let registry = ThemeRegistry::global(cx);
    let dark = slots::theme_config(palette, ThemeMode::Dark, registry.default_dark_theme());
    let light = slots::theme_config(palette, ThemeMode::Light, registry.default_light_theme());
    cx.set_global(ActivePalette(palette));
    Theme::update(cx, |theme| {
        theme.dark_theme = Rc::new(dark);
        theme.light_theme = Rc::new(light);
    });
    let mode = Theme::global(cx).mode;
    Theme::change(mode, None, cx);
}

pub fn roles(cx: &App) -> &'static ColourRoles {
    let palette = cx
        .try_global::<ActivePalette>()
        .map_or(&OBELUS, |active| active.0);
    palette.side(cx.theme().mode)
}

#[cfg(test)]
mod tests {
    use super::palette::{Rgb, SyntaxRoles};
    use gpui_kit::component::{ThemeConfig, ThemeConfigColors};
    use gpui_kit::{Hsla, TestAppContext, px};

    use super::*;

    const MODES: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    const PALETTES: [&Palette; 1] = [&OBELUS];

    fn start(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_palette(&OBELUS, cx);
        });
    }

    fn theme_in(mode: ThemeMode, cx: &mut TestAppContext) -> Theme {
        cx.update(|cx| Theme::change(mode, None, cx));
        cx.run_until_parked();
        cx.update(|cx| cx.theme().clone())
    }

    fn unset_slots(colors: &ThemeConfigColors) -> Vec<String> {
        let serde_json::Value::Object(slots) =
            serde_json::to_value(colors).expect("the colour slots serialize")
        else {
            panic!("the colour slots are not an object");
        };
        slots
            .into_iter()
            .filter(|(_, value)| value.is_null())
            .map(|(name, _)| name)
            .collect()
    }

    #[test]
    fn every_palette_sets_every_colour_slot_including_the_private_base_hues() {
        for palette in PALETTES {
            for mode in MODES {
                let config = slots::theme_config(palette, mode, &ThemeConfig::default());
                assert_eq!(
                    unset_slots(&config.colors),
                    Vec::<String>::new(),
                    "{} in {mode:?}",
                    palette.name
                );
            }
        }
    }

    #[test]
    fn unset_slots_finds_a_slot_left_at_the_default() {
        let mut config = slots::theme_config(&OBELUS, ThemeMode::Dark, &ThemeConfig::default());
        config.colors.title_bar = None;
        assert_eq!(unset_slots(&config.colors), ["title_bar.background"]);
    }

    #[gpui_kit::test]
    fn each_mode_takes_its_side_of_the_palette(cx: &mut TestAppContext) {
        start(cx);
        for mode in MODES {
            let theme = theme_in(mode, cx);
            let roles = OBELUS.side(mode);
            let slots_and_roles = [
                ("background", theme.background, roles.background),
                ("foreground", theme.foreground, roles.foreground),
                ("sidebar", theme.sidebar, roles.sidebar),
                ("title_bar", theme.title_bar, roles.raised),
                ("muted", theme.muted, roles.muted),
                (
                    "muted_foreground",
                    theme.muted_foreground,
                    roles.muted_foreground,
                ),
                ("accent", theme.accent, roles.accent),
                ("popover", theme.popover, roles.popover),
                ("primary", theme.primary, roles.primary),
                ("border", theme.border, roles.border),
                ("input", theme.input, roles.input),
                ("danger", theme.danger, roles.error),
                ("success", theme.success, roles.success),
                ("warning", theme.warning, roles.warning),
                ("info", theme.info, roles.info),
                ("magenta", theme.magenta, roles.magenta),
                ("blue", theme.blue, roles.blue),
            ];
            for (slot, colour, role) in slots_and_roles {
                assert_eq!(colour, Hsla::from(role), "{slot} in {mode:?}");
            }
            assert_eq!(
                theme.highlight_theme.style.editor_background,
                Some(Hsla::from(roles.code_background)),
                "{mode:?}"
            );
        }
    }

    #[gpui_kit::test]
    fn hovered_list_rows_take_the_accent_at_partial_opacity(cx: &mut TestAppContext) {
        start(cx);
        for mode in MODES {
            let theme = theme_in(mode, cx);
            let accent = Hsla::from(OBELUS.side(mode).accent);
            assert_eq!(
                Hsla {
                    a: 1.,
                    ..theme.list_hover
                },
                accent,
                "{mode:?}"
            );
            assert!(theme.list_hover.a < 1., "{mode:?}");
        }
    }

    #[gpui_kit::test]
    fn a_selected_row_stands_out_from_the_background_more_than_a_hovered_one(
        cx: &mut TestAppContext,
    ) {
        start(cx);
        for mode in MODES {
            let theme = theme_in(mode, cx);
            let distance = |row: Hsla| (theme.background.blend(row).l - theme.background.l).abs();
            let (selected, hovered) = (distance(theme.list_active), distance(theme.list_hover));
            assert!(selected > hovered, "{selected} <= {hovered} in {mode:?}");
        }
    }

    #[gpui_kit::test]
    fn both_modes_share_the_radius_fonts_body_size_and_flat_surfaces(cx: &mut TestAppContext) {
        start(cx);
        for mode in MODES {
            let theme = theme_in(mode, cx);
            assert_eq!(theme.radius, px(6.), "{mode:?}");
            assert_eq!(theme.radius_lg, px(8.), "{mode:?}");
            assert_eq!(theme.font_size, px(14.), "{mode:?}");
            assert_eq!(theme.font_family, "Inter", "{mode:?}");
            assert_eq!(theme.mono_font_family, "JetBrains Mono", "{mode:?}");
            assert!(!theme.shadow, "{mode:?}");
        }
    }

    #[gpui_kit::test]
    fn the_roles_accessor_follows_the_active_appearance(cx: &mut TestAppContext) {
        start(cx);
        for mode in MODES {
            theme_in(mode, cx);
            let card = cx.update(|cx| roles(cx).card);
            assert_eq!(card, OBELUS.side(mode).card, "{mode:?}");
        }
    }

    #[gpui_kit::test]
    fn the_status_buttons_follow_each_sides_declared_style(cx: &mut TestAppContext) {
        start(cx);
        let light = theme_in(ThemeMode::Light, cx);
        assert_eq!(light.button_success, Hsla::from(OBELUS.light.success));
        assert_eq!(
            light.button_success_foreground,
            Hsla::from(OBELUS.light.success_foreground)
        );
        let dark = theme_in(ThemeMode::Dark, cx);
        assert!(dark.button_success.a < 1.);
        assert_eq!(
            dark.button_success_foreground,
            Hsla::from(OBELUS.dark.success)
        );
    }

    #[test]
    fn dark_surfaces_lighten_from_sidebar_to_window_to_raised_to_cards() {
        let roles = &OBELUS.dark;
        let lightness =
            [roles.sidebar, roles.background, roles.raised, roles.card].map(|c| Hsla::from(c).l);
        assert!(
            lightness.is_sorted_by(|darker, lighter| darker < lighter),
            "{lightness:?}"
        );
    }

    #[test]
    fn light_surfaces_darken_from_window_to_raised_to_sidebar_and_cards() {
        let roles = &OBELUS.light;
        for sunken in [roles.sidebar, roles.card] {
            let lightness = [roles.background, roles.raised, sunken].map(|c| Hsla::from(c).l);
            assert!(
                lightness.is_sorted_by(|lighter, darker| lighter > darker),
                "{lightness:?}"
            );
        }
    }

    #[gpui_kit::test]
    fn installing_while_already_dark_applies_the_dark_surfaces_at_once(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);
            install_palette(&OBELUS, cx);
        });
        cx.run_until_parked();
        assert_eq!(
            cx.update(|cx| cx.theme().background),
            Hsla::from(OBELUS.dark.background)
        );
    }

    #[gpui_kit::test]
    fn the_palette_survives_a_change_to_the_theme_registry(cx: &mut TestAppContext) {
        start(cx);
        for mode in MODES {
            theme_in(mode, cx);
            cx.update(|cx| {
                ThemeRegistry::global_mut(cx);
            });
            cx.run_until_parked();
            let theme = cx.update(|cx| cx.theme().clone());
            let roles = OBELUS.side(mode);
            assert_eq!(theme.background, Hsla::from(roles.background), "{mode:?}");
            assert_eq!(
                highlight_color(&theme, "keyword"),
                Hsla::from(roles.syntax.keyword),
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

    type SyntaxRole = fn(&SyntaxRoles) -> Rgb;

    const HIGHLIGHT_NAME_ROLES: [(&str, SyntaxRole); 34] = [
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

    #[gpui_kit::test]
    fn each_highlight_name_takes_its_palette_colour_in_both_modes(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        for palette in PALETTES {
            cx.update(|cx| install_palette(palette, cx));
            for mode in MODES {
                let theme = theme_in(mode, cx);
                let syntax = &palette.side(mode).syntax;
                for (name, role) in HIGHLIGHT_NAME_ROLES {
                    assert_eq!(
                        highlight_color(&theme, name),
                        Hsla::from(role(syntax)),
                        "{name} in {} {mode:?}",
                        palette.name
                    );
                }
            }
        }
    }

    #[test]
    fn each_syntax_palette_gives_the_main_roles_their_own_hue() {
        let main_roles: [(&str, SyntaxRole); 8] = [
            ("keyword", |p| p.keyword),
            ("function", |p| p.function),
            ("type_name", |p| p.type_name),
            ("string", |p| p.string),
            ("constant", |p| p.constant),
            ("attribute", |p| p.attribute),
            ("property", |p| p.property),
            ("comment", |p| p.comment),
        ];
        for palette in PALETTES {
            for mode in MODES {
                let syntax = &palette.side(mode).syntax;
                for (ix, (role, color)) in main_roles.iter().enumerate() {
                    for (other, other_color) in &main_roles[ix + 1..] {
                        assert_ne!(
                            color(syntax),
                            other_color(syntax),
                            "{role} and {other} share a hue in {} {mode:?}",
                            palette.name
                        );
                    }
                }
            }
        }
    }

    #[gpui_kit::test]
    fn comments_are_italic_and_titles_semibold_in_both_modes(cx: &mut TestAppContext) {
        start(cx);
        for mode in MODES {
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
}
