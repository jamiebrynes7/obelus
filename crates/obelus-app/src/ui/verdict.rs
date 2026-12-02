use gpui_kit::component::ActiveTheme;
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
        Verdict::ChangesRequested => theme.warning,
        Verdict::Dismissed => theme.muted_foreground,
    }
}
