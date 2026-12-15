use std::collections::HashSet;
use std::{env, process};

use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, FontStyle, FontWeight, SharedString, font};
use obelus_app::test_support::install_theme;

const TEST_NAME: &str = "every_bundled_face_resolves_to_its_own_font_in_the_theme_families";
const BUNDLED_WEIGHTS: [FontWeight; 4] = [
    FontWeight::NORMAL,
    FontWeight::MEDIUM,
    FontWeight::SEMIBOLD,
    FontWeight::BOLD,
];
const BUNDLED_STYLES: [FontStyle; 2] = [FontStyle::Normal, FontStyle::Italic];

enum Invocation {
    List { ignored: bool },
    Run,
    Skip,
}

fn invocation(arguments: &[String]) -> Invocation {
    if arguments.iter().any(|argument| argument == "--list") {
        let ignored = arguments.iter().any(|argument| argument == "--ignored");
        return Invocation::List { ignored };
    }
    let mut skips = Vec::new();
    let mut filters = Vec::new();
    let mut remaining = arguments.iter();
    while let Some(argument) = remaining.next() {
        if argument == "--skip" {
            skips.extend(remaining.next());
        } else if !argument.starts_with("--") {
            filters.push(argument);
        }
    }
    let skipped = skips.iter().any(|skip| TEST_NAME.contains(skip.as_str()));
    let filtered_out = !filters.is_empty()
        && !filters
            .iter()
            .any(|filter| TEST_NAME.contains(filter.as_str()));
    if skipped || filtered_out {
        Invocation::Skip
    } else {
        Invocation::Run
    }
}

fn faces_not_resolving_to_their_own_font(cx: &App) -> Vec<String> {
    let theme = cx.theme();
    let families: [SharedString; 2] = [theme.font_family.clone(), theme.mono_font_family.clone()];
    let text_system = cx.text_system();
    let mut seen = HashSet::new();
    let mut failures = Vec::new();
    for family in families {
        for weight in BUNDLED_WEIGHTS {
            for style in BUNDLED_STYLES {
                let face = gpui_kit::Font {
                    weight,
                    style,
                    ..font(family.clone())
                };
                let id = text_system.resolve_font(&face);
                let resolved_directly = text_system
                    .get_font_for_id(id)
                    .is_some_and(|resolved| resolved.family == family);
                if !resolved_directly || !seen.insert(id) {
                    failures.push(format!("{family} {weight:?} {style:?}"));
                }
            }
        }
    }
    failures
}

fn main() {
    let arguments: Vec<String> = env::args().skip(1).collect();
    match invocation(&arguments) {
        Invocation::List { ignored: false } => {
            println!("{TEST_NAME}: test");
            return;
        }
        Invocation::List { ignored: true } | Invocation::Skip => return,
        Invocation::Run => {}
    }
    gpui_platform::headless().run(|cx| {
        gpui_kit::init(cx);
        install_theme(cx).expect("the theme installs");
        let failures = faces_not_resolving_to_their_own_font(cx);
        if failures.is_empty() {
            println!("test {TEST_NAME} ... ok");
            process::exit(0);
        }
        eprintln!("these faces do not resolve to a bundled font of their own: {failures:?}");
        process::exit(1);
    });
    eprintln!("the headless app returned before checking the bundled fonts");
    process::exit(1);
}
