mod annotation;
mod annotation_card;
pub(crate) mod annotation_id;
mod block_scroller;
mod column;
mod comments_column;
mod content;
mod decision_draft;
pub(crate) mod diff;
mod drawn_image;
mod excerpt;
mod file_change;
mod file_filter;
mod file_tree;
mod file_tree_items;
mod file_tree_source;
mod find_bar;
mod find_query;
mod finished_annotation;
mod image_regions;
mod image_zoom;
mod lightbox;
mod line_counts;
mod line_ending;
mod line_number_press;
mod line_selection_gestures;
mod markdown;
mod matches;
mod navigator;
mod nothing_to_review;
mod notice;
mod read_state;
mod recorded_decision;
mod review_description;
mod review_panes;
mod reviewed_files;
mod session_header;
mod session_labels;
mod shown_content;
mod shown_doc;
mod sidebar;
mod start_comment_drag;
mod status;
mod step_direction;
mod table_of_contents;
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod test_support;
mod title_bar;
mod verdict;
mod window;

pub use title_bar::unified_title_bar;
pub use window::QueueWindow;

pub fn bind_keys(cx: &mut gpui_kit::App) {
    annotation_card::bind_keys(cx);
    find_bar::bind_keys(cx);
    lightbox::bind_keys(cx);
}
