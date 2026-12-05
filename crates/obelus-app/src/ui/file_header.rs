use std::rc::Rc;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::diff::{DiffFile, DiffFileStatus, DiffState};
use gpui_kit::component::h_flex;
use gpui_kit::{
    AnyElement, App, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, TestSupportExt, div, prelude::*,
};

use crate::ui::line_counts::{CountedLabel, LineCounts};

pub type HeaderSuffix = Rc<dyn Fn(&DiffFile, &mut App) -> AnyElement>;

pub fn file_header(
    file: &DiffFile,
    state: &Entity<DiffState>,
    suffix: Option<&HeaderSuffix>,
    cx: &mut App,
) -> AnyElement {
    let suffix = suffix.map(|suffix| suffix(file, cx));
    let foreground = cx.theme().muted_foreground;
    let path = file.path().clone();
    let state = state.downgrade();
    h_flex()
        .id("file-header-toggle")
        .test_support()
        .min_w_0()
        .gap_2()
        .my_neg_1()
        .py_1()
        .ml_neg_1()
        .pl_1()
        .mr_neg_3()
        .pr_3()
        .cursor_pointer()
        .child(
            div()
                .min_w_0()
                .flex_1()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(shown_name(file)),
        )
        .when(!is_single_column(file), |row| {
            row.child(
                div()
                    .text_xs()
                    .text_color(foreground)
                    .child(CountedLabel::counts(LineCounts::of_file(file)).styled(cx.theme())),
            )
        })
        .when_some(status_label(file.status()), |row, label| {
            row.child(div().text_xs().text_color(foreground).child(label))
        })
        .when_some(suffix, |row, suffix| {
            row.child(
                div()
                    .id("file-header-suffix")
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(suffix),
            )
        })
        .on_click(move |_, _, cx| {
            state
                .update(cx, |state, cx| {
                    let collapsed = !state.is_file_collapsed(&path);
                    state.set_file_collapsed(&path, collapsed, cx)
                })
                .ok();
        })
        .into_any_element()
}

fn shown_name(file: &DiffFile) -> SharedString {
    match (file.original_path(), file.modified_path()) {
        (Some(old), Some(new)) if old != new => format!("{old} → {new}").into(),
        _ => file.path().clone(),
    }
}

fn is_single_column(file: &DiffFile) -> bool {
    matches!(
        file.status(),
        DiffFileStatus::Unchanged | DiffFileStatus::Conflicted
    )
}

fn status_label(status: DiffFileStatus) -> Option<&'static str> {
    match status {
        DiffFileStatus::Added => Some("Added file"),
        DiffFileStatus::Deleted => Some("Deleted file"),
        DiffFileStatus::Renamed => Some("Renamed"),
        DiffFileStatus::Copied => Some("Copied"),
        DiffFileStatus::Conflicted => Some("Conflicts"),
        _ => None,
    }
}
