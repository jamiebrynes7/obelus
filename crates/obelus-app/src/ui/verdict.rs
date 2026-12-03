use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::{ActiveTheme, Colorize};
use gpui_kit::{App, Hsla};
use obelus_protocol::Verdict;

pub fn verdict_action(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Approved => "Approve",
        Verdict::ChangesRequested => "Request changes",
        Verdict::Dismissed => "Dismiss",
    }
}

pub fn verdict_label(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Approved => "Approved",
        Verdict::ChangesRequested => "Changes requested",
        Verdict::Dismissed => "Dismissed",
    }
}

pub fn verdict_color(verdict: Verdict, cx: &App) -> Hsla {
    let theme = cx.theme();
    match verdict {
        Verdict::Approved => theme.success,
        Verdict::ChangesRequested if theme.is_dark() => theme.warning,
        Verdict::ChangesRequested => theme.warning.darken(0.35),
        Verdict::Dismissed => theme.muted_foreground,
    }
}

pub fn verdict_button_variant(verdict: Verdict) -> ButtonVariant {
    match verdict {
        Verdict::Approved => ButtonVariant::Success,
        Verdict::ChangesRequested => ButtonVariant::Danger,
        Verdict::Dismissed => ButtonVariant::Default,
    }
}

pub fn verdict_button_is_filled(verdict: Verdict) -> bool {
    matches!(
        verdict_button_variant(verdict),
        ButtonVariant::Success | ButtonVariant::Danger
    )
}

pub fn solid_verdict_button_divider(verdict: Verdict, cx: &App) -> Option<Hsla> {
    let theme = cx.theme();
    if theme.is_dark() {
        return None;
    }
    match verdict_button_variant(verdict) {
        ButtonVariant::Success => Some(theme.success.opacity(0.6)),
        ButtonVariant::Danger => Some(theme.danger.opacity(0.6)),
        _ => None,
    }
}
