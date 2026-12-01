---
name: producing-ui-evidence
description: Use when you need to see what obelus-app renders — "render the queue window", "screenshot this UI change", "show me the sidebar", or when adding or changing a UI scenario. Renders named scenarios of the real app to PNG headlessly (no window on screen, no OS permissions) and explains how to write a new one.
---

# Producing UI Evidence

The `ui-scenarios` example in `crates/obelus-app/examples/ui-scenarios/` renders the real queue window to PNG headlessly. Each scenario is a committed Rust function: it starts with a fresh isolated daemon and app, puts the UI into a state, and the runner captures that state as `<out>/<scenario>.png`.

Read the PNGs with the Read tool to look at them.

## Running scenarios

List the scenarios:

```bash
direnv exec . cargo run -q -p obelus-app --example ui-scenarios
```

Render some of them:

```bash
direnv exec . cargo run -q -p obelus-app --example ui-scenarios -- queue-across-groups open-annotate-session --out target/ui-evidence/scratch
```

- `--out` is created if missing; each scenario writes `<out>/<scenario>.png` at 1920×1280 (the window's 960×640 at scale 2, light appearance).
- An unknown name fails the run before anything renders and lists the valid names.
- A scenario that fails — returns an error, panics (e.g. `click` on an id that is missing or unmarked), or has a `wait_until` miss its 10s deadline — leaves no PNG, removing any from an earlier run. The rest still run, and the process exits non-zero listing each failure with its reason.
- Only gpui content is rendered: there is no title bar or traffic lights. Text uses system fonts, so renders differ across macOS versions.
- Put output under `target/` (gitignored). Never commit PNGs.

## Writing a scenario

Scenarios live in `scenarios/`, one file per UI surface they show, named after its module in `crates/obelus-app/src/ui/` (`sidebar.rs`, `content.rs`, ...). Each file has a `SCENARIOS` slice; a new file is added to `GROUPS` in `scenarios/mod.rs`. Add a function and register it in its file's `SCENARIOS` under a stable kebab-case name, unique across all files, describing the state it shows. For example (not a registered scenario):

```rust
fn open_session_example(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(annotate_session("Draft the release notes", "/repos/alpha"))?;
    harness.wait_until("the session is listed", |window, _| {
        window.try_find_by_label("Draft the release notes").is_some()
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })?;
    harness.wait_until("the markdown document is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    })
}
```

The `Harness` (`harness.rs`) gives a scenario:

- `file(NewSession)` — files a session into the scenario's own daemon and returns its id. Fixtures are in `obelus_protocol::test_support` (`annotate_session`, `review_session`, `annotate_filing`, `review_filing`).
- `update_window(|window, cx| ...)` — drive the UI with gpui-kit's `TestWindowExt` (`click`, `scroll`, `hover`, `press`, `input`, `drag_to`, ...) and query it with `TestQueryExt` (`try_find`, `find_all_by_role`, `try_find_by_label`, ...).
- `wait_until(description, condition)` — renders frames until the condition holds or 10s pass. The app talks to the daemon asynchronously, so wait on what you expect to see after every filing and every interaction; never capture on a guess. Write the description as the state you are waiting for ("the session is listed").

The runner captures the last frame `wait_until` rendered, after the function returns `Ok`, so end the function by waiting for the exact state the PNG should show.

## Marking elements to target

Element queries and interactions find only elements that carry `.role(...)` or `.test_support()`. An `.id(...)` alone is not enough — for example the `sidebar` container is not targetable today. When a scenario needs an element that is not marked:

- give it `.role(Role::...)` when a role is semantically right (a list, list item, alert, status, document), plus `.test_support()` and an `.aria_label(...)` if it should be found by label;
- otherwise give it `.test_support()` alone.

`.test_support()` compiles to the element itself without gpui-kit's `test-support` feature, so marking costs nothing in the shipped app. See `crates/obelus-app/src/ui/sidebar.rs` for marked rows and groups.

The example is compiled by `cargo clippy --all-targets` and `cargo test`, so a scenario that no longer builds against the UI fails local validation and CI. Nothing runs the scenarios automatically; render them yourself after changing one.
