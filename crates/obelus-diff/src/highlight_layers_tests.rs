use gpui_kit::{HighlightStyle, rgb};

use super::highlight_layers::merge_highlights;

#[test]
fn overlapping_inline_and_text_selection_highlights_preserve_syntax_and_precedence() {
    let syntax_color = rgb(0x336699).into();
    let inline_color = rgb(0x884422).into();
    let text_selection_color = rgb(0x225588).into();
    let highlights = merge_highlights(
        8,
        vec![
            (
                0..8,
                HighlightStyle {
                    color: Some(syntax_color),
                    ..Default::default()
                },
            ),
            (
                2..7,
                HighlightStyle {
                    background_color: Some(inline_color),
                    ..Default::default()
                },
            ),
            (
                4..6,
                HighlightStyle {
                    background_color: Some(text_selection_color),
                    ..Default::default()
                },
            ),
        ],
    );
    assert_eq!(
        highlights
            .iter()
            .map(|(range, _)| range.clone())
            .collect::<Vec<_>>(),
        vec![0..2, 2..4, 4..6, 6..7, 7..8]
    );
    assert!(
        highlights
            .iter()
            .all(|(_, style)| style.color == Some(syntax_color))
    );
    assert_eq!(
        highlights
            .iter()
            .map(|(_, style)| style.background_color)
            .collect::<Vec<_>>(),
        vec![
            None,
            Some(inline_color),
            Some(text_selection_color),
            Some(inline_color),
            None
        ]
    );
    assert!(merge_highlights(0, vec![]).is_empty());
}

#[test]
fn highlight_sweep_restores_lower_precedence_after_edges_and_clamps_invalid_ranges() {
    let layers = vec![
        (
            0..12,
            HighlightStyle {
                fade_out: Some(0.2),
                ..Default::default()
            },
        ),
        (
            4..8,
            HighlightStyle {
                fade_out: Some(0.7),
                ..Default::default()
            },
        ),
        (
            2..6,
            HighlightStyle {
                fade_out: Some(0.9),
                ..Default::default()
            },
        ),
        (
            7..7,
            HighlightStyle {
                fade_out: Some(1.),
                ..Default::default()
            },
        ),
        (
            11..15,
            HighlightStyle {
                fade_out: Some(1.),
                ..Default::default()
            },
        ),
    ];
    let merged = merge_highlights(10, layers);
    assert_eq!(
        merged
            .iter()
            .map(|(range, style)| (range.clone(), style.fade_out))
            .collect::<Vec<_>>(),
        vec![
            (0..2, Some(0.2)),
            (2..4, Some(0.9)),
            (4..6, Some(0.9)),
            (6..8, Some(0.7)),
            (8..10, Some(0.2)),
        ]
    );
}
