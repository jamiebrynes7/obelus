mod harness;
mod scenarios;

use std::io;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::Context as _;
use gpui_kit::PlatformTextSystem;
use gpui_kit::component::ThemeMode;

use crate::harness::Harness;
use crate::scenarios::Scenario;

struct Request {
    scenarios: Vec<&'static Scenario>,
    out: PathBuf,
    appearance: ThemeMode,
}

const USAGE: &str = "usage: ui-scenarios <scenario>... --out <dir> [--appearance light|dark]";

fn main() -> ExitCode {
    let request = match parse(std::env::args().skip(1)) {
        Ok(Some(request)) => request,
        Ok(None) => {
            list_scenarios();
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("error: {error:#}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = std::fs::create_dir_all(&request.out) {
        eprintln!("error: failed to create {}: {error}", request.out.display());
        return ExitCode::FAILURE;
    }
    let text_system = gpui_platform::current_platform(true).text_system();
    let failures: Vec<_> = request
        .scenarios
        .iter()
        .filter_map(|scenario| {
            let png = request.out.join(format!("{}.png", scenario.name));
            match render(scenario, Arc::clone(&text_system), request.appearance, &png) {
                Ok(()) => {
                    println!("{}: wrote {}", scenario.name, png.display());
                    None
                }
                Err(error) => Some((scenario.name, error)),
            }
        })
        .collect();
    if failures.is_empty() {
        return ExitCode::SUCCESS;
    }
    eprintln!(
        "{} of {} scenarios failed:",
        failures.len(),
        request.scenarios.len()
    );
    for (name, error) in &failures {
        eprintln!("  {name}: {error:#}");
    }
    ExitCode::FAILURE
}

fn parse(mut args: impl Iterator<Item = String>) -> anyhow::Result<Option<Request>> {
    let mut names = Vec::new();
    let mut out = None;
    let mut appearance = None;
    while let Some(arg) = args.next() {
        if arg == "--out" {
            let dir = args
                .next()
                .filter(|dir| !dir.starts_with("--"))
                .context("--out needs a directory")?;
            anyhow::ensure!(out.is_none(), "--out given more than once");
            out = Some(PathBuf::from(dir));
        } else if arg == "--appearance" {
            let mode = args.next().context("--appearance needs light or dark")?;
            anyhow::ensure!(appearance.is_none(), "--appearance given more than once");
            appearance = Some(parse_appearance(&mode)?);
        } else if arg.starts_with("--") {
            anyhow::bail!("unknown option {arg}; {USAGE}");
        } else {
            names.push(arg);
        }
    }
    if names.is_empty() {
        anyhow::ensure!(out.is_none(), "--out given without any scenario names");
        anyhow::ensure!(
            appearance.is_none(),
            "--appearance given without any scenario names"
        );
        return Ok(None);
    }
    let mut scenarios = Vec::new();
    let mut unknown = Vec::new();
    for name in &names {
        match find(name) {
            Some(scenario) => scenarios.push(scenario),
            None => unknown.push(name.as_str()),
        }
    }
    anyhow::ensure!(
        unknown.is_empty(),
        "unknown scenario {}; valid scenarios are {}",
        unknown.join(", "),
        scenario_names().join(", ")
    );
    let out = out.context("--out <dir> is required when naming scenarios")?;
    Ok(Some(Request {
        scenarios,
        out,
        appearance: appearance.unwrap_or(ThemeMode::Light),
    }))
}

fn parse_appearance(mode: &str) -> anyhow::Result<ThemeMode> {
    match mode {
        "light" => Ok(ThemeMode::Light),
        "dark" => Ok(ThemeMode::Dark),
        _ => anyhow::bail!("unknown appearance {mode}; valid appearances are light, dark"),
    }
}

fn find(name: &str) -> Option<&'static Scenario> {
    scenarios::all().find(|scenario| scenario.name == name)
}

fn scenario_names() -> Vec<&'static str> {
    scenarios::all().map(|scenario| scenario.name).collect()
}

fn list_scenarios() {
    println!("{USAGE}");
    println!("scenarios:");
    for name in scenario_names() {
        println!("  {name}");
    }
}

fn render(
    scenario: &Scenario,
    text_system: Arc<dyn PlatformTextSystem>,
    appearance: ThemeMode,
    png: &Path,
) -> anyhow::Result<()> {
    remove_stale(png)?;
    panic::catch_unwind(AssertUnwindSafe(|| {
        let mut harness = Harness::start(text_system, appearance)?;
        (scenario.run)(&mut harness)?;
        harness.capture_last_frame(png)
    }))
    .unwrap_or_else(|payload| Err(anyhow::anyhow!("panicked: {}", panic_message(&*payload))))
}

fn remove_stale(png: &Path) -> anyhow::Result<()> {
    match std::fs::remove_file(png) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            Err(error).with_context(|| format!("failed to remove the previous {}", png.display()))
        }
        _ => Ok(()),
    }
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> &str {
    payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied())
        .unwrap_or("with a non-string payload")
}
