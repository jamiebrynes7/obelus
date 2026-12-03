use std::rc::Rc;

use gpui_kit::component::{Colorize, Theme, ThemeConfig, ThemeMode, ThemeRegistry};
use gpui_kit::{App, Hsla, Pixels, SharedString, px, rgb};

const DARK_THEME_NAME: &str = "Obelus Dark";
const BODY_FONT_SIZE: Pixels = px(14.);

const SURFACE_BASE: u32 = 0x1f1f1e;
const SURFACE_SUNKEN: u32 = 0x1a1918;
const SURFACE_RAISED: u32 = 0x262523;
const SURFACE_OVERLAY: u32 = 0x2f2d2b;
const SURFACE_HIGHLIGHT: u32 = 0x4a4745;
const BORDER: u32 = 0x36332f;
const MUTED_TEXT: u32 = 0xada9a5;

pub fn install_dark_palette(cx: &mut App) {
    let dark = Rc::new(dark_palette(ThemeRegistry::global(cx).default_dark_theme()));
    Theme::update(cx, |theme| theme.dark_theme = dark);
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

fn dark_palette(registered_dark: &ThemeConfig) -> ThemeConfig {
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
    if let Some(highlight) = &mut theme.highlight {
        highlight.editor_background = Some(hsla(SURFACE_BASE));
        highlight.editor_active_line = Some(hsla(SURFACE_RAISED));
    }
    theme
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
            install_dark_palette(cx);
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
    fn installing_while_already_dark_applies_the_palette_at_once(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            change_mode(ThemeMode::Dark, cx);
            install_dark_palette(cx);
        });
        cx.run_until_parked();
        assert_eq!(cx.update(|cx| cx.theme().background), hsla(SURFACE_BASE));
    }

    #[gpui_kit::test]
    fn the_palette_survives_a_change_to_the_theme_registry(cx: &mut TestAppContext) {
        start(cx);
        theme_in(ThemeMode::Dark, cx);
        cx.update(|cx| {
            ThemeRegistry::global_mut(cx);
        });
        cx.run_until_parked();
        assert_eq!(cx.update(|cx| cx.theme().background), hsla(SURFACE_BASE));
    }

    #[gpui_kit::test]
    fn light_mode_keeps_the_registered_light_theme(cx: &mut TestAppContext) {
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
