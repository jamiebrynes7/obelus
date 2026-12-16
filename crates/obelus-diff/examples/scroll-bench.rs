use std::borrow::Cow;
use std::fmt::Write as _;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context as _;
use gpui_kit::component::Theme;
use gpui_kit::{
    AnyWindowHandle, AppContext, Context, Entity, HeadlessAppContext, IntoElement, ParentElement,
    PlatformInput, PlatformTextSystem, Render, ScrollDelta, ScrollEvent, Styled, Window, div,
    point, px, size,
};
use obelus_diff::{Diff, DiffFile, DiffHoverHighlight, DiffMode, DiffSide, DiffState, RowDrawing};

const CODE_FONT: &[u8] = include_bytes!(concat!(
    env!(
        "OBELUS_APP_FONTS",
        "build the benchmark inside the flake's devShell, which provides the bundled fonts"
    ),
    "/JetBrainsMono-Regular.ttf"
));
const FILES: usize = 176;
const HUNKS_PER_FILE: usize = 12;
const WARM_UP_FRAMES: usize = 60;
const MEASURED_FRAMES: usize = 1200;
const ROUNDS: usize = 3;
const SCROLLS: [(&str, f32); 2] = [("slow, 20px a frame", 20.), ("fast, 300px a frame", 300.)];
const DRAWINGS: [(&str, RowDrawing); 2] = [
    ("elements", RowDrawing::Elements),
    ("painted", RowDrawing::Painted),
];
const MODES: [(&str, DiffMode); 2] = [("unified", DiffMode::Unified), ("split", DiffMode::Split)];

struct DiffAlone {
    state: Entity<DiffState>,
}

impl Render for DiffAlone {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            Diff::new(&self.state)
                .size_full()
                .hover_highlight(DiffHoverHighlight::LineNumber),
        )
    }
}

fn main() -> anyhow::Result<()> {
    let patch = match std::env::args_os().nth(1) {
        Some(path) => std::fs::read_to_string(path).context("failed to read the patch")?,
        None => large_patch(),
    };
    let files = DiffFile::parse(&patch)
        .map_err(|error| anyhow::anyhow!("failed to parse the patch: {error}"))?;
    let text_system = gpui_platform::current_platform(true).text_system();
    println!(
        "{:<9} {:<9} {:<21} {:>9} {:>9} {:>9}",
        "rows", "view", "scroll", "median", "p95", "worst"
    );
    for round in 1..=ROUNDS {
        println!("round {round}");
        for (mode_name, mode) in MODES {
            for ((scroll_name, pixels), (drawing_name, drawing)) in SCROLLS
                .into_iter()
                .flat_map(|scroll| DRAWINGS.map(|drawing| (scroll, drawing)))
            {
                let mut draws = scroll(
                    Arc::clone(&text_system),
                    files.clone(),
                    mode,
                    pixels,
                    drawing,
                )?;
                draws.sort_unstable();
                println!(
                    "{drawing_name:<9} {mode_name:<9} {scroll_name:<21} {:>9} {:>9} {:>9}",
                    milliseconds(at_percentile(&draws, 50)),
                    milliseconds(at_percentile(&draws, 95)),
                    milliseconds(at_percentile(&draws, 100)),
                );
            }
        }
    }
    Ok(())
}

fn scroll(
    text_system: Arc<dyn PlatformTextSystem>,
    files: Vec<DiffFile>,
    mode: DiffMode,
    pixels: f32,
    drawing: RowDrawing,
) -> anyhow::Result<Vec<Duration>> {
    let mut cx = HeadlessAppContext::with_platform(
        text_system,
        Arc::new(gpui_kit::assets::Assets),
        gpui_platform::current_headless_renderer,
    );
    cx.allow_parking();
    cx.update(|cx| {
        gpui_kit::init(cx);
        obelus_diff::init(cx);
        drawing.apply(cx);
        Theme::global_mut(cx).mono_font_family = "JetBrains Mono".into();
        cx.text_system().add_fonts(vec![Cow::Borrowed(CODE_FONT)])
    })
    .context("failed to register the code font")?;
    let first_file = files[0].path().clone();
    let state = cx.update(|cx| cx.new(|cx| DiffState::new(files, cx).with_mode(mode)));
    let shown = state.clone();
    let window: AnyWindowHandle = cx
        .open_window(size(px(1280.), px(800.)), |_, cx| {
            cx.new(|_| DiffAlone { state: shown })
        })
        .context("failed to open a window")?
        .into();
    cx.run_until_parked();

    let mut draws = Vec::with_capacity(MEASURED_FRAMES);
    for frame in 0..WARM_UP_FRAMES + MEASURED_FRAMES {
        let drawn_in = cx.update_window(window, |_, window, cx| {
            window.dispatch_event(wheel_down(pixels), cx);
            let started = Instant::now();
            window.draw(cx).clear(cx);
            started.elapsed()
        })?;
        cx.run_until_parked();
        if frame >= WARM_UP_FRAMES {
            draws.push(drawn_in);
        }
    }
    let scrolled_past = cx
        .update(|cx| state.read(cx).top_visible_line(DiffSide::Modified))
        .context("no line is visible after scrolling")?;
    anyhow::ensure!(
        scrolled_past.path() != &first_file,
        "the diff did not scroll past its first file"
    );
    Ok(draws)
}

fn wheel_down(pixels: f32) -> PlatformInput {
    PlatformInput::Scroll(ScrollEvent {
        position: point(px(640.), px(400.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(-pixels))),
        ..Default::default()
    })
}

fn at_percentile(sorted: &[Duration], percentile: usize) -> Duration {
    sorted[(sorted.len() - 1) * percentile / 100]
}

fn milliseconds(duration: Duration) -> String {
    format!("{:.2}ms", duration.as_secs_f64() * 1000.)
}

fn large_patch() -> String {
    let mut patch = String::new();
    for file in 0..FILES {
        let path = format!("crates/queue/src/module_{file:03}.rs");
        writeln!(patch, "diff --git a/{path} b/{path}").unwrap();
        writeln!(patch, "--- a/{path}\n+++ b/{path}").unwrap();
        for hunk in 0..HUNKS_PER_FILE {
            push_hunk(&mut patch, file, hunk);
        }
    }
    patch
}

fn push_hunk(patch: &mut String, file: usize, hunk: usize) {
    let first = hunk * 40 + 1;
    let tag = format!("{file}_{hunk}");
    writeln!(patch, "@@ -{first},14 +{first},16 @@ impl Queue{file} {{").unwrap();
    for line in [
        format!(" pub fn attach_{tag}(&mut self, id: SessionId) -> Result<(), Error> {{"),
        format!("     let session_{tag} = self.sessions.get(&id).ok_or(Error::Missing(id))?;"),
        format!("-    if session_{tag}.state != State::Pending && !self.accepts_late {{"),
        format!("-        return Err(Error::Decided(\"{tag} was already decided\"));"),
        format!("+    if session_{tag}.state.is_decided() && !self.accepts_late {{"),
        format!("+        tracing::warn!(session = %id, \"{tag} arrived late\");"),
        format!("+        return Err(Error::Decided(\"{tag} was decided before it arrived\"));"),
        "     }".to_owned(),
        format!("     let attached_{tag} = self.attachments.entry(id).or_default();"),
        format!("-    attached_{tag}.push(Attachment::new({hunk}, {file}));"),
        format!("+    attached_{tag}.push(Attachment::named(\"{tag}\", {hunk}, {file}));"),
        format!("+    self.revision_{tag} += 1;"),
        format!("     for listener_{tag} in self.listeners.iter().filter(|it| it.is_live()) {{"),
        format!("         listener_{tag}.notify(Event::Attached {{ id, count: {hunk} }});"),
        "     }".to_owned(),
        format!("     self.persist(\"{tag}\").map_err(|error| Error::Store(error.into()))?;"),
        format!("     debug_assert!(attached_{tag}.len() >= 1 && session_{tag}.id == id);"),
        "     Ok(())".to_owned(),
        " }".to_owned(),
    ] {
        writeln!(patch, "{line}").unwrap();
    }
}
