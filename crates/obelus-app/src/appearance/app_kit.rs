use gpui_kit::component::ThemeMode;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication};
use objc2_foundation::NSArray;

pub struct AppKitAppearance {
    main_thread: MainThreadMarker,
}

impl AppKitAppearance {
    pub fn on_main_thread() -> Option<Self> {
        MainThreadMarker::new().map(|main_thread| Self { main_thread })
    }

    pub fn theme_mode(&self) -> ThemeMode {
        theme_mode_of(&NSApplication::sharedApplication(self.main_thread).effectiveAppearance())
    }
}

fn theme_mode_of(appearance: &NSAppearance) -> ThemeMode {
    let (aqua, dark_aqua) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
    let best =
        appearance.bestMatchFromAppearancesWithNames(&NSArray::from_slice(&[aqua, dark_aqua]));
    if best.is_some_and(|best| &*best == dark_aqua) {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    }
}

#[cfg(test)]
mod tests {
    use objc2_app_kit::{
        NSAppearanceName, NSAppearanceNameAccessibilityHighContrastAqua,
        NSAppearanceNameAccessibilityHighContrastDarkAqua,
    };

    use super::*;

    fn theme_mode_named(name: &NSAppearanceName) -> ThemeMode {
        theme_mode_of(&NSAppearance::appearanceNamed(name).unwrap())
    }

    #[test]
    fn aqua_is_light() {
        assert_eq!(
            theme_mode_named(unsafe { NSAppearanceNameAqua }),
            ThemeMode::Light
        );
    }

    #[test]
    fn dark_aqua_is_dark() {
        assert_eq!(
            theme_mode_named(unsafe { NSAppearanceNameDarkAqua }),
            ThemeMode::Dark
        );
    }

    #[test]
    fn increased_contrast_aqua_is_light() {
        assert_eq!(
            theme_mode_named(unsafe { NSAppearanceNameAccessibilityHighContrastAqua }),
            ThemeMode::Light
        );
    }

    #[test]
    fn increased_contrast_dark_aqua_is_dark() {
        assert_eq!(
            theme_mode_named(unsafe { NSAppearanceNameAccessibilityHighContrastDarkAqua }),
            ThemeMode::Dark
        );
    }
}
