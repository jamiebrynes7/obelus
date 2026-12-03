---
# obelus-h38u
title: Richer displays in annotate sessions via obelus:<display> fences
status: draft
type: feature
created_at: 2026-12-03T20:32:20Z
updated_at: 2026-12-03T20:32:20Z
blocked_by:
    - obelus-qf2w
---

**Idea:** let agents ask for richer displays in annotate sessions through fences the app draws itself, instead of supporting HTML.

## Convention (settled)

- A drawn fence is a fenced code block tagged `obelus:<display>`, e.g. ` ```obelus:mermaid `. The tag alone opts in; untagged or plain-language fences (` ```mermaid `) stay code blocks.
- A drawn fence is one block for annotation: its `lines` are the fence's source lines and its `quote` is the fence source, so the protocol and decision shape don't change.
- A fence its display can't draw (unknown display, bad body) falls back to a code block of its source.
- The block kind is a general drawn fence naming its display; each display adds a variant and a renderer. `obelus:mermaid` (epic obelus-qf2w) is the first and establishes the seam.

## Candidates

Add to this list when a session would have been clearer with a display; promote a candidate to its own bean once it has come up more than once.

- Callouts (note / warning), possibly also GitHub `> [!NOTE]` alerts, which agents already write
- Charts, from gpui-component's chart components (bar, line, area, pie, sankey)
- Side-by-side comparison of two snippets or options

## Open

- How agents learn the displays: likely one reference section in the skills that call `obelus annotate`.
- Whether `obelus annotate` validates drawn fences or leaves it to the app (leaning: app only, via the fallback).

## Background

HTML was considered first. Tag-level HTML through `TextView::html` needs our own block end-line mapping; browser-accurate HTML needs a web view (gpui-wry draws over gpui, a new dependency). Drawn fences reuse the markdown pipeline and gpui-component's `markdown_block_parser` / `markdown_block_renderer` hooks.
