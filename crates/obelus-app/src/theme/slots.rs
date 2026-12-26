use gpui_kit::component::highlighter::{HighlightThemeStyle, ThemeStyle};
use gpui_kit::component::{Colorize, ThemeConfig, ThemeConfigColors, ThemeMode};
use gpui_kit::{Hsla, SharedString, transparent_black};
use serde_json::json;

use super::fonts::{CODE_FONT_FAMILY, UI_FONT_FAMILY};
use super::palette::{ColourRoles, Palette, Rgb, StatusButtons, SyntaxRoles};

const BODY_FONT_SIZE: f32 = 14.;
const RADIUS: usize = 6;
const LARGE_RADIUS: usize = 8;
const HOVER_OPACITY: f32 = 0.9;
const PRESS_DARKEN: f32 = 0.15;
const ROW_HOVER_OPACITY: f32 = 0.6;
const ROW_SELECTED_OPACITY: f32 = 0.12;
const TINTED_BUTTON_OPACITIES: [f32; 3] = [0.2, 0.3, 0.4];
const OUTLINE_BUTTON_OPACITIES: [f32; 3] = [0.3, 0.5, 0.7];
const DRAG_BORDER_OPACITY: f32 = 0.65;
const DROP_TARGET_OPACITY: f32 = 0.2;
const CHART_GRID_OPACITY: f32 = 0.6;
const CHART_STEP: f32 = 0.2;
const BASE_HUE_LIGHT_OPACITY: f32 = 0.8;
const OVERLAY: Hsla = gpui_kit::hsla(0., 0., 0., 0.2);

pub fn theme_config(palette: &Palette, mode: ThemeMode, registered: &ThemeConfig) -> ThemeConfig {
    let roles = palette.side(mode);
    let mut config = registered.clone();
    config.name = theme_name(palette, mode);
    config.mode = mode;
    config.font_family = Some(UI_FONT_FAMILY.into());
    config.mono_font_family = Some(CODE_FONT_FAMILY.into());
    config.font_size = Some(BODY_FONT_SIZE);
    config.radius = Some(RADIUS);
    config.radius_lg = Some(LARGE_RADIUS);
    config.shadow = Some(false);
    config.colors = colour_slots(roles);
    let highlight = config
        .highlight
        .get_or_insert_with(HighlightThemeStyle::default);
    paint_editor(highlight, roles);
    paint_syntax(highlight, &roles.syntax);
    config
}

fn theme_name(palette: &Palette, mode: ThemeMode) -> SharedString {
    let appearance = match mode {
        ThemeMode::Light => "Light",
        ThemeMode::Dark => "Dark",
    };
    format!("{} {appearance}", palette.name).into()
}

struct ButtonSlots {
    background: Hsla,
    hover: Hsla,
    active: Hsla,
    foreground: Hsla,
}

impl ButtonSlots {
    fn status(style: StatusButtons, colour: Rgb, foreground: Rgb) -> Self {
        let colour = Hsla::from(colour);
        let [background, hover, active] =
            TINTED_BUTTON_OPACITIES.map(|amount| colour.mix_oklab(transparent_black(), amount));
        match style {
            StatusButtons::Tinted => Self {
                background,
                hover,
                active,
                foreground: colour,
            },
            StatusButtons::Solid => Self {
                background: colour,
                hover: colour.darken(PRESS_DARKEN),
                active: colour.darken(2. * PRESS_DARKEN),
                foreground: Hsla::from(foreground),
            },
        }
    }
}

struct StateSlots {
    hover: Hsla,
    active: Hsla,
}

impl StateSlots {
    fn of(colour: Rgb, background: Rgb) -> Self {
        let colour = Hsla::from(colour);
        Self {
            hover: Hsla::from(background).blend(colour.opacity(HOVER_OPACITY)),
            active: colour.darken(PRESS_DARKEN),
        }
    }
}

fn colour_slots(roles: &ColourRoles) -> ThemeConfigColors {
    let r = roles;
    let input = Hsla::from(r.input);
    let outline = |amount| slot(input.mix_oklab(transparent_black(), amount));
    let row_hover = Hsla::from(r.accent).opacity(ROW_HOVER_OPACITY);
    let row_selected = Hsla::from(r.foreground).opacity(ROW_SELECTED_OPACITY);
    let primary = StateSlots::of(r.primary, r.background);
    let error = StateSlots::of(r.error, r.background);
    let success = StateSlots::of(r.success, r.background);
    let warning = StateSlots::of(r.warning, r.background);
    let info = StateSlots::of(r.info, r.background);
    let error_button = ButtonSlots::status(r.status_buttons, r.error, r.error_foreground);
    let success_button = ButtonSlots::status(r.status_buttons, r.success, r.success_foreground);
    let warning_button = ButtonSlots::status(r.status_buttons, r.warning, r.warning_foreground);
    let info_button = ButtonSlots::status(r.status_buttons, r.info, r.info_foreground);
    let chart = Hsla::from(r.info);

    let mut s = ThemeConfigColors::default();
    s.background = slot(r.background);
    s.foreground = slot(r.foreground);
    s.border = slot(r.border);
    s.input = slot(r.input);
    s.ring = slot(r.ring);
    s.selection = slot(r.selection);
    s.caret = slot(r.foreground);
    s.overlay = slot(OVERLAY);
    s.window_border = slot(r.border);

    s.accent = slot(r.accent);
    s.accent_foreground = slot(r.accent_foreground);
    s.muted = slot(r.muted);
    s.muted_foreground = slot(r.muted_foreground);
    s.popover = slot(r.popover);
    s.popover_foreground = slot(r.popover_foreground);
    s.accordion = slot(r.background);
    s.group_box = slot(r.background);
    s.group_box_foreground = slot(r.foreground);
    s.group_box_title_foreground = slot(r.muted_foreground);
    s.description_list_label = slot(r.raised);
    s.description_list_label_foreground = slot(r.muted_foreground);
    s.skeleton = slot(r.raised);

    s.primary = slot(r.primary);
    s.primary_foreground = slot(r.primary_foreground);
    s.primary_hover = slot(primary.hover);
    s.primary_active = slot(primary.active);
    s.secondary = slot(r.muted);
    s.secondary_foreground = slot(r.foreground);
    s.secondary_hover = slot(r.control);
    s.secondary_active = slot(r.raised);

    let [button, button_hover, button_active] = OUTLINE_BUTTON_OPACITIES.map(outline);
    s.button = button;
    s.button_hover = button_hover;
    s.button_active = button_active;
    s.button_foreground = slot(r.foreground);
    s.button_primary = slot(r.primary);
    s.button_primary_hover = slot(primary.hover);
    s.button_primary_active = slot(primary.active);
    s.button_primary_foreground = slot(r.primary_foreground);
    s.button_secondary = slot(r.muted);
    s.button_secondary_hover = slot(r.control);
    s.button_secondary_active = slot(r.raised);
    s.button_secondary_foreground = slot(r.foreground);

    s.danger = slot(r.error);
    s.danger_foreground = slot(r.error_foreground);
    s.danger_hover = slot(error.hover);
    s.danger_active = slot(error.active);
    s.button_danger = slot(error_button.background);
    s.button_danger_hover = slot(error_button.hover);
    s.button_danger_active = slot(error_button.active);
    s.button_danger_foreground = slot(error_button.foreground);

    s.success = slot(r.success);
    s.success_foreground = slot(r.success_foreground);
    s.success_hover = slot(success.hover);
    s.success_active = slot(success.active);
    s.button_success = slot(success_button.background);
    s.button_success_hover = slot(success_button.hover);
    s.button_success_active = slot(success_button.active);
    s.button_success_foreground = slot(success_button.foreground);

    s.warning = slot(r.warning);
    s.warning_foreground = slot(r.warning_foreground);
    s.warning_hover = slot(warning.hover);
    s.warning_active = slot(warning.active);
    s.button_warning = slot(warning_button.background);
    s.button_warning_hover = slot(warning_button.hover);
    s.button_warning_active = slot(warning_button.active);
    s.button_warning_foreground = slot(warning_button.foreground);

    s.info = slot(r.info);
    s.info_foreground = slot(r.info_foreground);
    s.info_hover = slot(info.hover);
    s.info_active = slot(info.active);
    s.button_info = slot(info_button.background);
    s.button_info_hover = slot(info_button.hover);
    s.button_info_active = slot(info_button.active);
    s.button_info_foreground = slot(info_button.foreground);

    s.link = slot(r.link);
    s.link_hover = slot(r.link);
    s.link_active = slot(r.link);
    s.drag_border = slot(Hsla::from(r.primary).opacity(DRAG_BORDER_OPACITY));
    s.drop_target = slot(Hsla::from(r.primary).opacity(DROP_TARGET_OPACITY));

    s.list = slot(r.background);
    s.list_even = slot(r.background);
    s.list_head = slot(r.background);
    s.list_hover = slot(row_hover);
    s.list_active = slot(row_selected);
    s.list_active_border = slot(r.ring);
    s.list_highlight_foreground = slot(r.info);

    s.table = slot(r.background);
    s.table_even = slot(r.background);
    s.table_head = slot(r.raised);
    s.table_head_foreground = slot(r.muted_foreground);
    s.table_foot = slot(r.raised);
    s.table_foot_foreground = slot(r.muted_foreground);
    s.table_hover = slot(row_hover);
    s.table_active = slot(row_selected);
    s.table_active_border = slot(r.ring);
    s.table_row_border = slot(r.border);

    s.sidebar = slot(r.sidebar);
    s.sidebar_foreground = slot(r.sidebar_foreground);
    s.sidebar_border = slot(r.border);
    s.sidebar_accent = slot(r.accent);
    s.sidebar_accent_foreground = slot(r.accent_foreground);
    s.sidebar_primary = slot(r.primary);
    s.sidebar_primary_foreground = slot(r.primary_foreground);

    s.title_bar = slot(r.raised);
    s.title_bar_border = slot(r.border);
    s.status_bar = slot(r.raised);
    s.status_bar_border = slot(r.border);
    s.tab = slot(transparent_black());
    s.tab_foreground = slot(r.muted_foreground);
    s.tab_active = slot(r.background);
    s.tab_active_foreground = slot(r.foreground);
    s.tab_bar = slot(r.raised);
    s.tab_bar_segmented = slot(r.raised);

    s.scrollbar = slot(transparent_black());
    s.scrollbar_thumb = slot(r.control);
    s.scrollbar_thumb_hover = slot(r.ring);
    s.progress_bar = slot(r.primary);
    s.slider_bar = slot(r.primary);
    s.slider_thumb = slot(r.background);
    s.switch = slot(r.control);
    s.switch_thumb = slot(r.background);

    s.chart_1 = slot(chart.lighten(2. * CHART_STEP));
    s.chart_2 = slot(chart.lighten(CHART_STEP));
    s.chart_3 = slot(chart);
    s.chart_4 = slot(chart.darken(CHART_STEP));
    s.chart_5 = slot(chart.darken(2. * CHART_STEP));
    s.chart_bullish = slot(r.success);
    s.chart_bearish = slot(r.error);
    s.chart_grid = slot(Hsla::from(r.border).opacity(CHART_GRID_OPACITY));

    with_base_hues(s, roles)
}

fn with_base_hues(slots: ThemeConfigColors, roles: &ColourRoles) -> ThemeConfigColors {
    let background = Hsla::from(roles.background);
    let hues = [
        ("red", roles.error),
        ("green", roles.success),
        ("blue", roles.blue),
        ("cyan", roles.info),
        ("yellow", roles.warning),
        ("magenta", roles.magenta),
    ];
    serde_json::to_value(&slots)
        .and_then(|mut value| {
            for (name, hue) in hues {
                let hue = Hsla::from(hue);
                let light = background.blend(hue.opacity(BASE_HUE_LIGHT_OPACITY));
                value[format!("base.{name}")] = json!(hue.to_hex());
                value[format!("base.{name}.light")] = json!(light.to_hex());
            }
            serde_json::from_value(value)
        })
        .inspect_err(|error| tracing::warn!(%error, "the base hues did not apply"))
        .unwrap_or(slots)
}

fn paint_editor(highlight: &mut HighlightThemeStyle, roles: &ColourRoles) {
    highlight.editor_background = Some(Hsla::from(roles.code_background));
    highlight.editor_gutter_background = Some(Hsla::from(roles.code_background));
    highlight.editor_foreground = Some(Hsla::from(roles.foreground));
    highlight.editor_active_line = Some(Hsla::from(roles.raised));
    highlight.editor_line_number = Some(Hsla::from(roles.muted_foreground));
    highlight.editor_active_line_number = Some(Hsla::from(roles.foreground));
    highlight.editor_invisible = Some(Hsla::from(roles.control));
}

fn paint_syntax(highlight: &mut HighlightThemeStyle, palette: &SyntaxRoles) {
    let syntax = &mut highlight.syntax;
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

fn colored(color: Rgb) -> Option<ThemeStyle> {
    syntax_style(json!({ "color": Hsla::from(color).to_hex() }))
}

fn italic(color: Rgb) -> Option<ThemeStyle> {
    syntax_style(json!({ "color": Hsla::from(color).to_hex(), "font_style": "italic" }))
}

fn semibold(color: Rgb) -> Option<ThemeStyle> {
    syntax_style(json!({ "color": Hsla::from(color).to_hex(), "font_weight": 600 }))
}

fn syntax_style(style: serde_json::Value) -> Option<ThemeStyle> {
    serde_json::from_value(style)
        .inspect_err(|error| tracing::warn!(%error, "a syntax style did not parse"))
        .ok()
}

fn slot(color: impl Into<Hsla>) -> Option<SharedString> {
    Some(color.into().to_hex().into())
}
