use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::ButtonVariant;
use gpui_kit::{App, Hsla};
use obelus_protocol::Verdict;

use crate::theme::{StatusButtons, roles};

enum VerdictTone {
    Success,
    Warning,
    Neutral,
}

fn verdict_tone(verdict: Verdict) -> VerdictTone {
    match verdict {
        Verdict::Approved => VerdictTone::Success,
        Verdict::ChangesRequested => VerdictTone::Warning,
        Verdict::Dismissed => VerdictTone::Neutral,
    }
}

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
    match verdict_tone(verdict) {
        VerdictTone::Success => theme.success,
        VerdictTone::Warning => theme.warning,
        VerdictTone::Neutral => theme.muted_foreground,
    }
}

pub fn verdict_button_variant(verdict: Verdict) -> ButtonVariant {
    match verdict_tone(verdict) {
        VerdictTone::Success => ButtonVariant::Success,
        VerdictTone::Warning => ButtonVariant::Warning,
        VerdictTone::Neutral => ButtonVariant::Default,
    }
}

pub fn verdict_button_has_status_variant(verdict: Verdict) -> bool {
    !matches!(verdict_tone(verdict), VerdictTone::Neutral)
}

pub fn solid_verdict_button_divider(verdict: Verdict, cx: &App) -> Option<Hsla> {
    if roles(cx).status_buttons != StatusButtons::Solid {
        return None;
    }
    verdict_button_has_status_variant(verdict).then(|| verdict_color(verdict, cx).opacity(0.6))
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;
    use gpui_kit::component::{Theme, ThemeMode};

    use super::*;
    use crate::theme::{change_mode, install};

    const STATUS_VERDICTS: [Verdict; 2] = [Verdict::Approved, Verdict::ChangesRequested];

    fn button_background_and_foreground(variant: ButtonVariant, theme: &Theme) -> (Hsla, Hsla) {
        match variant {
            ButtonVariant::Success => (theme.button_success, theme.button_success_foreground),
            ButtonVariant::Warning => (theme.button_warning, theme.button_warning_foreground),
            ButtonVariant::Danger => (theme.button_danger, theme.button_danger_foreground),
            ButtonVariant::Info => (theme.button_info, theme.button_info_foreground),
            other => panic!("{other:?} is not a status variant"),
        }
    }

    fn start(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            obelus_diff::init(cx);
            install(cx).expect("the theme installs");
        });
    }

    fn in_mode(mode: ThemeMode, cx: &mut TestAppContext) {
        cx.update(|cx| change_mode(mode, cx));
        cx.run_until_parked();
    }

    #[test]
    fn approve_and_request_changes_are_status_buttons_and_dismiss_is_not() {
        for verdict in STATUS_VERDICTS {
            assert!(verdict_button_has_status_variant(verdict), "{verdict:?}");
        }
        assert!(!verdict_button_has_status_variant(Verdict::Dismissed));
    }

    #[gpui_kit::test]
    fn a_status_verdict_button_is_painted_in_its_verdicts_colour(cx: &mut TestAppContext) {
        start(cx);
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            in_mode(mode, cx);
            cx.update(|cx| {
                let theme = cx.theme();
                for verdict in STATUS_VERDICTS {
                    let (background, foreground) =
                        button_background_and_foreground(verdict_button_variant(verdict), theme);
                    let painted = match roles(cx).status_buttons {
                        StatusButtons::Solid => background,
                        StatusButtons::Tinted => foreground,
                    };
                    assert_eq!(
                        painted,
                        verdict_color(verdict, cx),
                        "{verdict:?} in {mode:?}"
                    );
                }
            });
        }
    }

    #[gpui_kit::test]
    fn a_solid_status_verdict_button_is_divided_in_its_verdicts_colour(cx: &mut TestAppContext) {
        start(cx);
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            in_mode(mode, cx);
            cx.update(|cx| {
                let solid = roles(cx).status_buttons == StatusButtons::Solid;
                for verdict in STATUS_VERDICTS {
                    let expected = solid.then(|| verdict_color(verdict, cx).opacity(0.6));
                    assert_eq!(
                        solid_verdict_button_divider(verdict, cx),
                        expected,
                        "{verdict:?} in {mode:?}"
                    );
                }
                assert_eq!(
                    solid_verdict_button_divider(Verdict::Dismissed, cx),
                    None,
                    "{mode:?}"
                );
            });
        }
    }
}
