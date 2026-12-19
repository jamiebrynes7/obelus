---
name: producing-ui-evidence
description: Use when you need to see what obelus-app renders — "render the queue window", "screenshot this UI change", "show me the sidebar", or when adding or changing a UI scenario. Renders named scenarios of the real app to PNG headlessly (no window on screen, no OS permissions), explains how to write a new one, and how to capture before/after evidence and run the user acceptance pass in Obelus.app.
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

- `--out` is created if missing; each scenario writes `<out>/<scenario>.png` at 2560×1600 (the window's 1280×800 at scale 2).
- `--appearance dark` renders the app as it looks with the system in dark mode; the default is `light`. The file names do not change, so render each appearance into its own `--out` directory (e.g. `.../after` and `.../after-dark`).
- An unknown name fails the run before anything renders and lists the valid names.
- A scenario that fails — returns an error, panics (e.g. `click` on an id that is missing or unmarked), or has a `wait_until` miss its 10s deadline — leaves no PNG, removing any from an earlier run. The rest still run, and the process exits non-zero listing each failure with its reason.
- Only gpui content is rendered: there is no native window chrome, so the traffic lights are missing from the empty space the sidebar's title bar row (or, with the sidebar hidden, the header's) leaves for them. Text uses the fonts bundled with the app (Inter for UI, JetBrains Mono for code), so renders do not depend on the fonts the system has installed.
- Put output under `target/` (gitignored). Never commit PNGs.

## Writing a scenario

Scenarios live in `scenarios/`, one file per UI surface they show, named after its module in `crates/obelus-app/src/ui/` (`sidebar.rs`, `content.rs`, ...). Each file has a `SCENARIOS` slice; a new file is added to `GROUPS` in `scenarios/mod.rs`. Add a function and register it in its file's `SCENARIOS` under a stable kebab-case name, unique across all files, describing the state it shows. For example (not a registered scenario):

```rust
fn open_session_example(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(annotate_session("Draft the release notes", "/repos/alpha"))?;
    harness.wait_until("the session is listed", |window, _| {
        listed_titles(window).iter().any(|title| title == "Draft the release notes")
    })?;
    harness.update_window(|window, cx| {
        window.click(session_row_id(&id), cx);
    })?;
    harness.wait_until("the markdown document is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    })
}
```

The `Harness` (`harness.rs`) gives a scenario:

- `file(NewSession)` — files a session into the scenario's own daemon and returns its id. Fixtures are in `obelus_protocol::test_support` (`annotate_session`, `review_session`, `annotate_filing`, `review_filing`).
- `update_window(|window, cx| ...)` — drive the UI with gpui-kit's `TestWindowExt` (`click`, `scroll`, `hover`, `press`, `input`, `drag_to`, ...) and query it with `TestQueryExt` (`try_find`, `find_all_by_role`, `try_find_by_label`, ...).
- `obelus_app::test_support` — `listed_titles`, `listed_pending_groups` and `listed_row` read the sessions the sidebar lists. Use them to wait for a session rather than `try_find_by_label(title)` or counting `Role::ListItem`: the session header repeats the title, and markdown list items are list items too. To click a session you filed, address its row by `session_row_id(&id)`; `listed_row(window, title)` is for a row you know only by its shown title.
- `wait_until(description, condition)` — renders frames until the condition holds or 10s pass. The app talks to the daemon asynchronously, so wait on what you expect to see after every filing and every interaction; never capture on a guess. Write the description as the state you are waiting for ("the session is listed").

The runner captures the last frame `wait_until` rendered, after the function returns `Ok`, so end the function by waiting for the exact state the PNG should show.

## Marking elements to target

Element queries and interactions find only elements that carry `.role(...)` or `.test_support()`. An `.id(...)` alone is not enough. When a scenario needs an element that is not marked:

- give it `.role(Role::...)` when a role is semantically right (a list, list item, alert, status, document), plus `.test_support()` and an `.aria_label(...)` if it should be found by label;
- otherwise give it `.test_support()` alone.

`.test_support()` compiles to the element itself without gpui-kit's `test-support` feature, so marking costs nothing in the shipped app. See `crates/obelus-app/src/ui/sidebar.rs` for marked rows and groups.

The example is compiled by `cargo clippy --all-targets` and `cargo test`, so a scenario that no longer builds against the UI fails local validation and CI. Nothing runs the scenarios automatically; render them yourself after changing one.

## Before/after evidence and the acceptance pass

When a bean changes what obelus-app renders, the implementer skills run a user acceptance pass before the subagent reviews. This section is how to produce the evidence for it.

### The evidence directory

Everything for one bean lives under `target/ui-evidence/<bean-id>/`:

```
target/ui-evidence/<bean-id>/
├── before/<scenario>.png   # rendered on the unchanged code
├── after/<scenario>.png    # rendered once the change is done
└── acceptance.md           # the page shown to the user
```

Images pair by scenario name: `before/<name>.png` and `after/<name>.png` show the same scenario.

1. **Before**, ahead of changing any code: pick the existing scenarios that show the surface the bean changes, or write new ones against the unchanged code, and render them into `before/`. A scenario for a screen that does not exist yet has no before image.
2. **After**, once the change is done: render the same scenarios, plus any written for new screens, into `after/`.

```bash
direnv exec . cargo run -q -p obelus-app --example ui-scenarios -- <scenario>... --out target/ui-evidence/<bean-id>/before
direnv exec . cargo run -q -p obelus-app --example ui-scenarios -- <scenario>... --out target/ui-evidence/<bean-id>/after
```

Look at the after renders yourself with the Read tool before showing them to the user; do not hand over a render that plainly fails the bean.

If `before/` is missing at review time, for example because it was never captured, do not check out or rebuild the base revision to recreate it. Show the after images alone and say on the page that the before images are missing.

### The acceptance page

Write `acceptance.md` in the evidence directory. It lists the bean's UI-relevant acceptance criteria first, then one section per scenario with a one-line description of what it shows and a before | after pair, referencing the images by relative path:

```markdown
# Acceptance: <bean-id> — <bean title>

## Criteria

- <each UI-relevant acceptance criterion from the bean>

## queue-across-groups

Sessions from two repositories, grouped by repository in the sidebar.

| Before | After |
| --- | --- |
| ![before](before/queue-across-groups.png) | ![after](after/queue-across-groups.png) |

## <new-scenario>

<what it shows>

New screen, no before.

![after](after/<new-scenario>.png)
```

When a before image is missing, state "Before missing." in its place and show the after image alone.

### The acceptance loop

File the page with the **requesting-user-review** skill as a document titled `Acceptance: <bean-id>`:

```bash
obelus annotate --title "Acceptance: <bean-id>" target/ui-evidence/<bean-id>/acceptance.md
```

The before and after images the page references are filed with it, so the user sees them in Obelus.app. Wait for the decision as that skill describes. If obelus fails in a way that skill says to stop on, tell the user with obelus's message, then treat the pass as declined: continue to the subagent reviews, and record `Acceptance: declined (<obelus's message>)` in the PR body.

A note on a screenshot comes back as an image annotation: `image` names the screenshot by its path relative to the page (e.g. `before/queue-across-groups.png`), so it says which side the annotation is about, and `region` is the pixel region `[x, y, width, height]`, of 2560×1600. Crop that region as `requesting-user-review` describes and read it to see what the annotation refers to.

Route on the `decision`:

- **`approved`** — triage the annotations and the overall comment as `requesting-user-review` describes (approve-with-nits, no new filing), continue to the subagent reviews, and record `Acceptance: approved` in the PR body. Any rendering change a nit made reaches the user in the code review.
- **`changes_requested`** — triage the annotations and the overall comment as `requesting-user-review` describes, making the changes it confirms; with no annotations and no comment, ask the user what to change instead of filing again. If code changed, clear `after/` and re-render it. Then file the page again, which is always a new session. Repeat until approved or dismissed.
- **`dismissed`** — the user declined the pass. Continue to the subagent reviews, and record `Acceptance: declined` in the PR body.
