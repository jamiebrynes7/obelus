Date: 2026-12-02

# Mermaid flowcharts in markdown sessions

## Purpose

Agents explain designs with Mermaid diagrams. In an annotate session today a Mermaid fence
shows as raw source in a code block, which the reviewer has to picture in their head. Draw
the diagram instead.

Pele (`obsidianmd/pele`, MIT) is a small, dependency-free Mermaid-to-SVG renderer in
TypeScript. obelus ports the part of it that draws flowcharts to Rust rather than
embedding a JavaScript engine.

### Success criteria

- A ` ```obelus:mermaid ` fence holding a flowchart, in a markdown session, shows as a drawn
  diagram in the app's theme colours, in both light and dark themes.
- For every flowchart in the parity corpus, the Rust port's SVG is byte-identical to
  Pele's `render()` output.
- Any other ` ```obelus:mermaid ` fence — another diagram type, or a flowchart that fails to
  parse — shows exactly as it does today: a code block of its source.
- A plain ` ```mermaid ` fence is not drawn; it stays a code block of its source.

### Out of scope

- Every diagram type other than flowchart. The port is shaped so more can be added later,
  each as its own decision.
- Pele's browser-only code: `mount()`, zoom, lazy loading.
- Interaction inside a diagram: clickable links, `click` callbacks, tooltips, selectable
  label text.
- Loading images or icons a diagram refers to. Those nodes draw without them.

## Decisions

### Port, don't embed

Pele is ported to Rust by hand, following its source module by module. No JavaScript
runtime ships in Obelus.app.

### Pinned upstream

The port tracks one pinned Pele release, starting at 1.13.0. Moving to a newer release is a
deliberate change: bump the pin, see which parity cases break, port the difference.

Pele's MIT licence notice ships with the ported code.

### A crate of its own

The port lives in a new workspace crate, `obelus-diagram`, with no gpui dependency. Its
interface is Mermaid source in, Pele-identical SVG out, or an error saying why the source
can't be drawn (unsupported diagram type, or a parse error).

### Same SVG as Pele, then themed

The port's output keeps Pele's CSS custom properties (`var(--pele-…)`) so it can be compared
byte-for-byte with Pele's. gpui draws SVG through resvg, which doesn't understand CSS custom
properties, so obelus-app runs a theming step that replaces each one with a concrete value
taken from the active gpui theme (colours, fonts, corner radius) before handing the SVG to
gpui as an image. A theme change re-runs only the theming step, not the layout.

Because the theming step only ever sees the port's own output, it needs to handle exactly
the custom-property forms the port emits, not arbitrary CSS.

### Parity testing against Pele itself

Reference SVGs come from running the pinned Pele release under Node. They are generated
when the tests run and never committed.

- Node joins the flake's devShell.
- The pinned Pele package is fetched by Nix, so local runs and CI use the same release.
- The parity test runs in CI as part of the flake checks. Without Node and Pele available it
  fails rather than skipping.

The parity corpus is Pele's own flowchart corpus (`tests/corpus/flowchart-docs.json` in
its repository) plus any cases obelus adds when a bug turns up.

## Markdown integration

### Drawn fences

Every fence obelus draws itself is named `obelus:<display>`, and `obelus:mermaid` is the
first. A fence's tag is all that marks it as one: plain ` ```mermaid ` stays an ordinary code
block, so agents opt in deliberately and one naming rule covers every display added later.

The block kind is a drawn fence carrying which display it is, not a Mermaid-specific kind,
so the next display adds a variant and a renderer rather than a parallel block kind. A
drawn fence that its display can't draw falls back to a code block of its source.

### Mermaid

The markdown parser makes an `obelus:mermaid` fence that `obelus-diagram` can draw a drawn
fence block. It stays one block for annotation purposes: a reviewer annotates the whole diagram, exactly
as they annotate a code block today. The block's source and accessible name are still the fence
source, so annotations and accessibility labels are unchanged.

The diagram is drawn at its natural size and scaled down to fit the content pane's width
if it's wider.
