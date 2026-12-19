use gpui_kit::ElementId;

use crate::DiffSide;

struct SideNames {
    row: &'static str,
    below: &'static str,
    #[cfg_attr(
        not(feature = "test-support"),
        expect(dead_code, reason = "only test marks carry a gutter id")
    )]
    gutter: &'static str,
}

fn side_names(side: DiffSide) -> SideNames {
    match side {
        DiffSide::Original => SideNames {
            row: "old",
            below: "below-old",
            gutter: "old-gutter",
        },
        DiffSide::Modified => SideNames {
            row: "new",
            below: "below-new",
            gutter: "new-gutter",
        },
    }
}

pub fn diff_row_id(side: DiffSide, ix: usize) -> ElementId {
    (side_names(side).row, ix).into()
}

pub fn below_line_id(side: DiffSide, ix: usize) -> ElementId {
    (side_names(side).below, ix).into()
}

pub fn diff_file_id(file: usize) -> ElementId {
    ("diff-file", file).into()
}

pub fn pinned_header_id(file: usize) -> ElementId {
    ("diff-pinned-header", file).into()
}

#[cfg(feature = "test-support")]
pub fn gutter_id(side: DiffSide) -> ElementId {
    side_names(side).gutter.into()
}

#[cfg(feature = "test-support")]
pub fn line_number_id(ix: usize) -> ElementId {
    ("line", ix).into()
}

#[cfg(feature = "test-support")]
pub fn source_id() -> ElementId {
    "source".into()
}
