---
# obelus-gldd
title: Show YAML front matter as a key/value table
status: completed
type: feature
priority: normal
created_at: 2026-12-18T10:46:48Z
updated_at: 2026-12-18T11:27:02Z
---

A document filed for annotation that opens with a YAML front matter block (`---` fences) currently renders badly: with front matter off in `ParseOptions::gfm()`, the opening fence draws a rule and the closing fence turns the metadata lines into a setext H2, which also lands in the Contents outline.

Turn on the markdown crate's `frontmatter` construct wherever obelus parses documents (`obelus-app` content/markdown.rs and `obelus-protocol` image_references.rs) and render the resulting YAML node as a metadata block above the document.

## Behaviour

- Front matter that is a YAML mapping shows as a two-column key/value table, parsed with saphyr (a new workspace dependency, agreed with the user at acceptance) so each cell maps to its written span.
- Values show as YAML reads them in plain text: quotes dropped, numbers as written, multi-line strings keep their line breaks. A list of plain values is a bulleted list; a nested mapping or nested list shows as its written yaml.
- Each key and value cell takes comments anchored to its written line and column span, across lines for a multi-line value.
- Front matter that is not a mapping (a bare list, a string, invalid YAML) shows as a yaml code block.
- Front matter is not a heading, does not appear in the Contents outline, and the content below it starts after a wider gap.

## Todo

- [x] Enable front matter parsing in obelus-app and obelus-protocol
- [x] Key/value table rendering, with raw yaml fallback
- [x] Comments anchor to the front matter block
- [x] Tests, and a ui-scenario showing a spec with front matter

## Summary of Changes

Filed documents are parsed with mdast front matter on (obelus_protocol::parsed_document, shared by the app and the CLI's image discovery); fragments stay plain GFM. A front matter mapping, parsed with saphyr for source spans, shows as a table whose first column heads each row (TableHead::FirstColumn): values as YAML reads them, plain lists bulleted, nested values as their written yaml, every key and value cell commentable at its written line/column span (Cell now holds a line range). Non-mapping front matter is a yaml code block. BlockKind::FrontMatter is never a heading, adds a wider gap after itself, and excerpts as "Front matter". Spec updated for front matter and multi-line cell anchors; three ui-scenarios added.
