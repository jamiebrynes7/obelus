use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::ButtonVariant;
use gpui_kit::{App, Hsla};
use obelus_protocol::Verdict;

use crate::theme::{StatusButtons, roles};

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
        Verdict::ChangesRequested => theme.warning,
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

pub fn verdict_button_has_status_variant(verdict: Verdict) -> bool {
    matches!(
        verdict_button_variant(verdict),
        ButtonVariant::Success | ButtonVariant::Danger
    )
}

pub fn solid_verdict_button_divider(verdict: Verdict, cx: &App) -> Option<Hsla> {
    if roles(cx).status_buttons != StatusButtons::Solid {
        return None;
    }
    let theme = cx.theme();
    match verdict_button_variant(verdict) {
        ButtonVariant::Success => Some(theme.success.opacity(0.6)),
        ButtonVariant::Danger => Some(theme.danger.opacity(0.6)),
        _ => None,
    }
}
