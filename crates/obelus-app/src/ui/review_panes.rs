use gpui_kit::{
    AnyElement, AnyView, AppContext, Context, Empty, Entity, IntoElement, Render, StyleRefinement,
    Styled, Subscription, WeakEntity, Window,
};

use crate::ui::QueueWindow;
use crate::ui::navigator::NavigatorColumn;

pub struct ReviewPanes {
    file_tree: Entity<FileTreePane>,
    diff: Entity<DiffPane>,
}

impl ReviewPanes {
    pub fn new(cx: &mut Context<QueueWindow>) -> Self {
        let queue_window = cx.entity();
        let file_tree = cx.new(|cx| FileTreePane::new(&queue_window, cx));
        let diff = cx.new(|_| DiffPane {
            queue_window: queue_window.downgrade(),
        });
        Self { file_tree, diff }
    }

    pub fn file_tree(&self, column: NavigatorColumn) -> AnyElement {
        let size = StyleRefinement::default()
            .w(column.width().pixels())
            .h_full()
            .flex_shrink_0();
        AnyView::from(self.file_tree.clone())
            .cached(size)
            .into_any_element()
    }

    pub fn diff(&self) -> AnyElement {
        AnyView::from(self.diff.clone()).into_any_element()
    }
}

struct FileTreePane {
    queue_window: WeakEntity<QueueWindow>,
    _redraws_with_queue_window: Subscription,
}

impl FileTreePane {
    fn new(queue_window: &Entity<QueueWindow>, cx: &mut Context<Self>) -> Self {
        Self {
            queue_window: queue_window.downgrade(),
            _redraws_with_queue_window: cx.observe(queue_window, |_, _, cx| cx.notify()),
        }
    }
}

impl Render for FileTreePane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        renders::count_file_tree();
        self.queue_window
            .update(cx, |queue_window, cx| queue_window.shown_file_tree(cx))
            .ok()
            .flatten()
            .unwrap_or_else(|| Empty.into_any_element())
    }
}

struct DiffPane {
    queue_window: WeakEntity<QueueWindow>,
}

impl Render for DiffPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.queue_window
            .update(cx, |queue_window, cx| queue_window.shown_diff_body(cx))
            .ok()
            .flatten()
            .unwrap_or_else(|| Empty.into_any_element())
    }
}

#[cfg(test)]
pub mod renders {
    use std::cell::Cell;

    thread_local! {
        static FILE_TREE: Cell<usize> = const { Cell::new(0) };
    }

    pub fn count_file_tree() {
        FILE_TREE.with(|renders| renders.set(renders.get() + 1));
    }

    pub fn of_file_tree() -> usize {
        FILE_TREE.with(Cell::get)
    }
}
