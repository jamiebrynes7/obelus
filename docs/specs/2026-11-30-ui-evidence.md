Date: 2026-11-30

# UI evidence: headless before/after renders and a user acceptance pass

## Purpose

When an agent changes what obelus-app renders, the user should see the change before reviewing
the code. This spec adds two things:

1. **UI scenarios**: named, committed Rust functions that put the real app into a chosen state
   and render it to a PNG headlessly, with no window on screen and no OS permissions.
2. **A user acceptance pass**: an optional step in the implementer skills. The user approves or
   annotates before/after renders of the change, before the existing review loop starts.

The renders are evidence for the local review only. They are not attached to PRs and not
compared against stored reference images.

## Verified facts this design rests on

Each of these was established by running prototypes against the real `obelus_app::start`
outside the repo, on 2026-11-30:

- gpui-pre 0.3.14 (via gpui-kit 0.11.0 `test-support`) provides `HeadlessAppContext`. It runs
  the test platform with `MetalHeadlessRenderer`, and `capture_screenshot(window)` returns an
  `image::RgbaImage` that `.save()` writes as PNG with no extra dependency.
- A real text system is needed for real glyphs. `gpui_platform::current_platform(true).text_system()`
  works only on the main thread. It panics under the libtest harness ("Mac platform not created
  on main thread"), which is why the runner is a binary.
- The context is built with
  `HeadlessAppContext::with_platform(text_system, Arc::new(()), current_headless_renderer)`,
  followed by `allow_parking()`. Readiness is reached by polling `run_until_parked` plus
  `render_frame` until a condition holds, the same pattern as `tests/queue_window.rs`.
- Output uses scale factor 2.0, light appearance (or dark, with `--appearance dark`) and a
  simulated clock. The window size comes from the app's own `WindowOptions` (960×640, so
  1920×1280 PNGs). Renders were byte-identical across runs on one machine. They use the fonts
  bundled with the app (Inter and JetBrains Mono), so they do not depend on the fonts the
  system has installed.
- The render covers gpui content only. There is no native title bar or traffic lights.
- gpui-kit's `TestWindowExt` drives the UI by element id: `click`, `scroll`, `hover`, `press`,
  `input`, `drag_to`, and others. It finds only elements that carry `.role(...)` or
  `.test_support()`. `.test_support()` compiles to the element itself without the
  `test-support` feature, so marking elements costs nothing in the shipped app.
- No macOS permission is involved. External alternatives were rejected: Accessibility and
  CGEvent posting are not granted to the terminal, and OS window capture misses hidden windows
  and may capture stale gpui frames.
- `plannotator annotate` renders local images referenced from markdown, by relative and by
  absolute path. Annotations on an image region come back in the feedback as the image name, the
  pixel region and the note.

## Architecture

```
UI scenario (Rust fn, committed)
  └─ runs inside the ui-scenarios example binary (main thread)
       ├─ TestDaemon (obelusd test-support): isolated home, seeded via obelus-client
       ├─ HeadlessAppContext + real text system + Metal headless renderer
       ├─ obelus_app::start → the real queue window
       ├─ TestWindowExt interactions + wait-until conditions
       └─ capture_screenshot → <out>/<scenario>.png

producing-ui-evidence skill
  ├─ before: run scenarios on unchanged code → target/ui-evidence/<bean-id>/before/
  ├─ after:  run scenarios after the change  → target/ui-evidence/<bean-id>/after/
  └─ acceptance page (markdown) → plannotator annotate --gate --json → loop until approved

task-implementer / orchestrated-implementer
  └─ new optional step "User acceptance" before the existing ontological → code → user review
```

## Components

### The `ui-scenarios` example (obelus-app)

- Invocation:
  `cargo run -p obelus-app --example ui-scenarios -- <scenario>... --out <dir>`.
  With no scenario names, it prints the available scenarios and exits successfully. It writes
  one `<dir>/<scenario>.png` per scenario and creates `<dir>` if needed.
- It is an example target, so it can use dev-dependencies (`obelusd` and `obelus-protocol` with
  `test-support`, and gpui-kit `test-support`). It gets the main thread for free. Enabling
  `gpui-platform`'s `test-support` feature in dev-dependencies is allowed if
  `current_headless_renderer` needs it; that is a feature of an existing dependency, not a new
  dependency.
- `cargo clippy --all-targets` and `cargo test` compile it, so it cannot rot. Nothing in CI runs
  it.
- Each scenario has a stable kebab-case name and a function that receives a harness. The
  harness exposes:
  - filing sessions into the scenario's daemon;
  - access to the app window for `TestWindowExt` interactions;
  - `wait_until(description, condition)`, using the same deadline-and-poll semantics as
    `tests/queue_window.rs`;
  - capture.

  Each scenario gets a fresh `TestDaemon` and app context, so scenarios are independent.
- Scenarios stay in the repo as living examples. A UI change adds or adjusts the scenarios that
  show it. Elements a scenario targets get `.role(...)` where the role is semantically right,
  and `.test_support()` otherwise.
- The waiting and daemon-seeding helpers duplicate what `tests/queue_window.rs` has. Whether to
  share them through a common module is left to implementation; sharing is preferred if it stays
  simple.

### The `producing-ui-evidence` project skill

Lives at `.claude/skills/producing-ui-evidence`. It covers:

- listing and running scenarios, and writing a new one, including marking target elements;
- the before/after flow and the evidence directory `target/ui-evidence/<bean-id>/`, which holds
  `before/`, `after/` and the acceptance page. `target/` is already gitignored;
- building the acceptance page and running the plannotator loop.

CLAUDE.md's Commands section gets one line pointing at the skill.

### The user acceptance step (both implementer skills)

This is a new optional step in `task-implementer` and `orchestrated-implementer`. It runs after
implementation and before the subagent reviews, so the review loop becomes: acceptance (when
applicable), then ontological review, then code review, then user code review.

- **Trigger: agent judgement.** The step runs when the change alters what obelus-app renders:
  layout, styling, content, or new or changed states. It is skipped for changes that do not
  affect rendering, and the agent says it skipped.
- **Before.** When the agent judges up front that a bean will change rendering, it picks or
  writes the scenarios against the unchanged code and captures `before/` before making the
  change. A scenario for a screen that does not exist yet has no before image, and the page says
  so.
- **After.** Once implementation is done, the agent re-runs the same scenarios into `after/`.
- **Page.** A markdown file in the evidence directory. It lists the bean's UI-relevant
  acceptance criteria. Then, for each scenario, it gives a one-line description of what the
  scenario shows and a before | after pair, or "new screen, no before".
- **Loop.** The agent runs `plannotator annotate --gate --json <page>`:
  - `approved`: continue to the review loop.
  - `annotated`: address each note, including notes on image regions; re-render `after/`;
    reopen the page. Repeat until approved.
  - `dismissed`: the user declined the pass. Continue to the review loop and record in the PR
    body that the acceptance pass was declined.

## Data flow

The bean id is the key for the evidence directory. Scenario names map one-to-one to PNG file
names, so `before/<name>.png` and `after/<name>.png` pair up by name. The acceptance page
references the images by relative path. Plannotator feedback flows back to the agent as text.

## Error handling

- **Unknown scenario name:** the runner exits non-zero, names the unknown scenario and lists the
  valid ones.
- **A wait-until condition that misses its deadline:** the run fails with the condition's
  description, the same way `tests/queue_window.rs` reports a timeout. The PNG is not written,
  so a half-rendered state never passes as evidence.
- **A failure in one scenario:** the runner still runs the rest, then exits non-zero listing the
  failures.
- **Metal device unavailable:** the runner fails with the renderer's error. There is no fallback
  renderer, because a blank or software render would be misleading evidence.
- **Before images missing at review time,** for example because the agent forgot to capture
  them: the agent says so on the page and shows after-only images. It does not try to rebuild
  the base revision.

## Testing seams

- Compilation through the existing `clippy --all-targets` and `cargo test` checks keeps
  scenarios building against the current UI.
- Running every scenario once, and opening one acceptance page in plannotator, is the manual
  acceptance check for this work.
- No new automated test exercises rendering, because Metal inside the `nix flake check` sandbox
  is unverified and pixel output is not asserted on.

## Out of scope

- Attaching renders to PRs.
- Visual regression: stored reference images, diffing, bundled fonts.
- The devShell breaking the system `swift`: unsetting `SDKROOT` and `DEVELOPER_DIR` fixes it,
  but it is deprioritised now that capture needs no Swift.
- Capturing native window chrome (title bar).
