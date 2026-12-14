---
# obelus-g5tn
title: Give code an Obelus syntax palette with distinct hues
status: completed
type: task
priority: normal
created_at: 2026-12-05T22:50:30Z
updated_at: 2026-12-05T23:05:17Z
---

Syntax colours come from gpui-component's stock Default Dark/Light highlight themes. In dark, keyword, function, attribute and property are near-identical pale blues; operator, punctuation, label, preproc and variable have no colour; number/boolean/constant/title share one yellow. In light, keyword/number/title/tag share one blue and comments are bright blue.

Give both modes an Obelus syntax palette in crates/obelus-app/src/theme.rs where every highlight name the syntect backend emits gets a clearly distinct, warm-surface-friendly colour.

- [x] Dark palette: distinct hues for keyword, function, type, string, number/constant, attribute/preproc, property; muted italic comments; subdued operators and punctuation
- [x] Light palette with the same roles
- [x] Tests pin that the roles are distinct in both modes
- [x] Before/after renders of a diff scenario accepted

## Summary of Changes

crates/obelus-app/src/theme.rs gives code an Obelus syntax palette in both modes. A SyntaxPalette of role colours (keyword coral, function sand, type teal, string green, constant lavender, attribute rose, property steel blue, muted italic comments, subdued operators and punctuation) is painted onto gpui-component's SyntaxColors by paint_syntax, for a new Obelus Light theme beside Obelus Dark. The light theme keeps the registered light surfaces; install_dark_palette became install_themes. ThemeStyle is non_exhaustive with no constructor, so styles are deserialized with serde_json, now a normal dependency of obelus-app.

Tests pin every painted highlight name to its palette colour in both modes, the main roles' hues as pairwise distinct, comments italic and titles semibold, and the palette surviving a theme-registry change. A diff-syntax-roles UI scenario (tests/fixtures/syntax-roles.patch, Rust and TypeScript) shows every role.
