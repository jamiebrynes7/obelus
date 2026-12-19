# Own the diff component

Date: 2026-12-16

## Why

Scrolling a large review drops frames, and the cause is mostly how gpui-kit's Diff draws rows. It
builds a nested tree of UI elements for every visible line and rebuilds it on every scroll frame. A
text editor paints its visible lines directly.

A 10-second sample of the running app (built from `031841e`) during scrolling had the main thread
busy 58% of the time. Of that frame time:

| Share | Work |
| --- | --- |
| ~36% | Building, laying out and discarding row elements, plus the accessibility tree |
| 26% | Painting |
| 24% | Shaping newly revealed text |
| 8% | Waiting for a free drawable |
| ~6% | Everything else |

The sample shows averages. It does not tie any single dropped frame to a cause.

Fixing this means replacing how the component draws code rows, which is a poor fit for an upstream
PR or a patch carried across version bumps. Separately, all seven upstream tasks queued under
obelus-yzuw are Diff changes. So obelus takes its own copy of the component and lets it diverge.

This reverses "Why not vendor the component" in `docs/gpui-kit-fork.md`. That section's costs still
hold, and we accept them: upstream's diff fixes no longer arrive with a version bump, and we adapt
the copy when gpui-kit's API changes.

## Decisions

### A new crate, `obelus-diff`

- It holds the Diff component: parsing, document model, state, line and text selection, and
  drawing. `obelus-app` uses it in place of `gpui_kit::component::diff`.
- It depends on gpui-kit for everything else (theme, buttons, scrolling, syntax highlighting) and on
  no other obelus crate.
- It is copied from 0.13.0, the version obelus runs, so the copy should change no behaviour.
- The component's own tests come with it.
- Three things it relies on inside gpui-kit come too: the private `language_name` helper, the diff's
  translated strings (English only), and its key bindings. gpui-kit still registers its own diff
  bindings, so ours use a separate key context.
- Nothing in the workspace may import gpui-kit's own Diff component once `obelus-app` has switched. An
  ast-grep rule enforces this, with rule tests, alongside the existing import rule
  (`no-gpui-in-view-models`).
- Upstream's comments are removed, as this repo requires. The crate keeps the Apache-2.0 licence
  text, and its README credits gpui-kit, names the version copied and says the files were modified.

### Copy first, then trim

The first change is a faithful copy. A second change removes what obelus does not need, so the new
row drawing has less to support. Unused is not the same as unwanted: the unused features are listed
first, and you choose which ones go.

### The fork stays

`[patch.crates-io]` and the fork stay as they are, for future changes outside the diff.
`docs/gpui-kit-fork.md` is updated to say that diff changes now belong in `obelus-diff`.

### Code rows painted by one element

Each code row becomes a single element that paints its own line numbers, backgrounds, highlights and
text, with no child elements. Rows stay in the existing list. File headers, hunk separators, folds
and comment cards stay as normal UI.

This starts as a prototype on a branch, with a temporary switch between the old and new rows in the
running app. It covers unified and split view. The prototype must also answer:

- Can such an element give VoiceOver the same per-line label it has today?
- Do the hover comment button, line-number drags, line clicks and text selection all work from the
  row's own geometry?

**You decide whether to keep it, by scrolling a large review in a release build with each kind of
row.** Benchmark numbers are background for that decision, not a pass mark.

If it is kept, the new rows must match the old ones in looks and behaviour before they land, and the
old rows and the switch are removed. If not, the prototype is dropped. `obelus-diff` stays either
way.

## Order

1. Copy the component into `obelus-diff` and switch `obelus-app` to it.
2. List what obelus does not use, and trim what you choose.
3. Add a scroll benchmark and record the baseline.
4. Build the prototype, record its numbers, and have you try it.
5. Finish the new rows, or drop them.

## Beans

- The seven upstream tasks (obelus-x9va, a2jm, n4nb, 585p, r3y2, iler, wnuy) are scrapped. The obelus
  bean each one unblocks takes over its notes and makes the change in `obelus-diff`. r3y2 has no open
  bean waiting on it, so it becomes a new one.
- The epic obelus-yzuw, and obelus-dea0, which removes the fork patch, have nothing left to track and
  are scrapped.
- obelus-2o5h and obelus-bv0p no longer wait on gpui-kit.
- obelus-zo6e (single line-number column) and obelus-29ft (line selection styling) wait for step 5, because
  they change the same drawing code. The others can start after step 2.
- obelus-9bxh (bump to 1.0.0) also has to adapt `obelus-diff`.

## Failure handling

The copy keeps the component's current behaviour, including what it does with a patch that does not
parse. No new failure modes are added.

## Testing

- The component's own tests, the existing `obelus-app` tests and the UI scenarios must pass after the
  copy, and the scenarios must render as before. The same holds after the trim and the new rows.
- The scroll benchmark lives in `obelus-diff` and draws the component on its own, not inside obelus,
  so nothing else in the app affects it. It draws a large multi-file patch without a window, at a slow
  and a fast scroll, in unified and split view. It reports median, 95th-percentile and worst draw time. It is run by
  hand, not in CI, because timings on shared machines are noisy. Headless frames have measured
  faster than real ones, so it only compares one version with another.
