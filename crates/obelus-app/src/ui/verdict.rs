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

impl From<Verdict> for VerdictTone {
    fn from(verdict: Verdict) -> Self {
        match verdict {
            Verdict::Approved => Self::Success,
            Verdict::ChangesRequested => Self::Warning,
            Verdict::Dismissed => Self::Neutral,
        }
    }
}

pub trait VerdictPresentation {
    fn action(self) -> &'static str;
    fn label(self) -> &'static str;
    fn color(self, cx: &App) -> Hsla;
    fn button_variant(self) -> ButtonVariant;
    fn has_status_button(self) -> bool;
    fn solid_button_divider(self, cx: &App) -> Option<Hsla>;
}

impl VerdictPresentation for Verdict {
    fn action(self) -> &'static str {
        match self {
            Self::Approved => "Approve",
            Self::ChangesRequested => "Request changes",
            Self::Dismissed => "Dismiss",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Approved => "Approved",
            Self::ChangesRequested => "Changes requested",
            Self::Dismissed => "Dismissed",
        }
    }

    fn color(self, cx: &App) -> Hsla {
        let theme = cx.theme();
        match VerdictTone::from(self) {
            VerdictTone::Success => theme.success,
            VerdictTone::Warning => theme.warning,
            VerdictTone::Neutral => theme.muted_foreground,
        }
    }

    fn button_variant(self) -> ButtonVariant {
        match VerdictTone::from(self) {
            VerdictTone::Success => ButtonVariant::Success,
            VerdictTone::Warning => ButtonVariant::Warning,
            VerdictTone::Neutral => ButtonVariant::Default,
        }
    }

    fn has_status_button(self) -> bool {
        !matches!(VerdictTone::from(self), VerdictTone::Neutral)
    }

    fn solid_button_divider(self, cx: &App) -> Option<Hsla> {
        if roles(cx).status_buttons != StatusButtons::Solid {
            return None;
        }
        self.has_status_button()
            .then(|| self.color(cx).opacity(0.6))
    }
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
            assert!(verdict.has_status_button(), "{verdict:?}");
        }
        assert!(!Verdict::Dismissed.has_status_button());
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
                        button_background_and_foreground(verdict.button_variant(), theme);
                    let painted = match roles(cx).status_buttons {
                        StatusButtons::Solid => background,
                        StatusButtons::Tinted => foreground,
                    };
                    assert_eq!(painted, verdict.color(cx), "{verdict:?} in {mode:?}");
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
                    let expected = solid.then(|| verdict.color(cx).opacity(0.6));
                    assert_eq!(
                        verdict.solid_button_divider(cx),
                        expected,
                        "{verdict:?} in {mode:?}"
                    );
                }
                assert_eq!(
                    Verdict::Dismissed.solid_button_divider(cx),
                    None,
                    "{mode:?}"
                );
            });
        }
    }
}
