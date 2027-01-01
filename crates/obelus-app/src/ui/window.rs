use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::base::TextSelection;
use gpui_kit::component::{ActiveTheme, Theme};
use gpui_kit::{
    AnyElement, App, AppContext, Context, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, Modifiers, ParentElement, Pixels, Point, Render, SharedString, Styled,
    Subscription, Task, Window, div, px,
};
use obelus_diff::DiffMode;
use obelus_protocol::{PixelRegion, SessionId, Verdict};

use crate::content::{DocRef, LoadFailure, OpenSession, Resolved, SessionContent};
use crate::daemon::{Connection, Link};
use crate::queue::read_state::ReadState;
use crate::queue::{DecidedIds, PendingOrder, READ_AFTER, ReadCountdown, SessionQueue};
use crate::ui::annotation::{AnnotationDraft, Cancelled, DocAnchor, DraftAnchor};
use crate::ui::annotation_id::AnnotationId;
use crate::ui::block_scroller::{BlockScroller, Fit};
use crate::ui::comments_column::{CommentsColumn, CommentsWidth};
use crate::ui::content::{ContentColumns, ContentSessions, OpenDecision};
use crate::ui::decision_draft::{DecisionDraft, Unsendable};
use crate::ui::diff::{ReviewDiff, ShownLines};
use crate::ui::drawn_image::ImageLoad;
use crate::ui::file_tree::file_tree;
use crate::ui::find_bar::{CloseFind, Find, FindBar, FindNext, FindPrevious, query_from_selection};
use crate::ui::lightbox::{
    CloseLightbox, Lightbox, LightboxMode, LightboxTool, NextImage, Press, PreviousImage, Release,
};
use crate::ui::line_selection_gestures::{LineSelectionFinished, LineSelectionGestureFollowers};
use crate::ui::matches::Findable;
use crate::ui::navigator::{NavigatorColumn, NavigatorWidth};
use crate::ui::reviewed_files::ReviewedFiles;
use crate::ui::session_header::{header_without_summary, session_header};
use crate::ui::shown_content::{ParsedContent, ShownContent};
use crate::ui::shown_doc::ShownDoc;
use crate::ui::sidebar::{SidebarSessions, SidebarView, SidebarWidth};
use crate::ui::step_direction::StepDirection;
use crate::ui::title_bar::{TitleBarPress, TitleBarRows};
use crate::ui::{content, diff, sidebar};

pub const QUEUE_WINDOW_CONTEXT: &str = "QueueWindow";
const NARROWEST_OPEN_SESSION: Pixels = px(360.);
const RELATIVE_LABEL_REFRESH: Duration = Duration::from_secs(60);
const BLOCK_POINTED_OUT_FOR: Duration = Duration::from_millis(1500);

pub struct QueueWindow {
    focus_handle: FocusHandle,
    link: Entity<Link>,
    queue: Entity<SessionQueue>,
    user_home: Option<PathBuf>,
    open_session: OpenSession<ShownContent>,
    last_seen_pending_order: PendingOrder,
    last_seen_decided_ids: DecidedIds,
    decision_drafts: HashMap<SessionId, DecisionDraft>,
    diff_mode: DiffMode,
    sidebar_view: SidebarView,
    sidebar_hidden: bool,
    sidebar_width: SidebarWidth,
    title_bar_press: TitleBarPress,
    navigator_column: NavigatorColumn,
    comments_column: CommentsColumn,
    pointings_started: u64,
    find_bar: Option<FindBar>,
    window_is_key: bool,
    read_countdown: ReadCountdown<Task<()>>,
    drawn_at_scale: f32,
    _rerender_as_time_passes: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl QueueWindow {
    pub fn new(
        link: Entity<Link>,
        queue: Entity<SessionQueue>,
        user_home: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        let keeps_focus_within_the_window = cx.on_focus_lost(window, |this, window, cx| {
            window.focus(&this.focus_handle, cx)
        });
        let rerender_on_link_change = cx.observe(&link, |this, link, cx| {
            if *link.read(cx).connection() == Connection::Connected {
                this.retry_session_waiting_for_daemon(cx);
            }
            cx.notify();
        });
        let rerender_on_queue_change = cx.observe(&queue, |this, queue, cx| {
            this.decision_drafts
                .retain(|id, _| queue.read(cx).is_pending(id));
            this.follow_open_session_out_of_pending(cx);
            this.close_open_session_once_pruned(cx);
            this.list_an_open_decided_session_under_done(cx);
            this.determine_read_countdown(cx);
            cx.notify();
        });
        let rerender_as_time_passes = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(RELATIVE_LABEL_REFRESH).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        });
        let recolors_found_matches = cx.observe_global::<Theme>(|this, cx| {
            if let Some(findable) = this.shown_findable_mut() {
                findable.recolor(cx);
                cx.notify();
            }
        });
        let runs_read_countdown_while_key =
            cx.observe_window_activation(window, |this, window, cx| {
                this.window_is_key = window.is_window_active();
                if this.window_is_key {
                    this.run_read_countdown(cx);
                } else {
                    this.read_countdown.rewind();
                }
            });
        let remeasures_docs_at_a_new_scale = cx.observe_window_bounds(window, |this, window, _| {
            this.follow_scale_factor(window.scale_factor())
        });
        let last_seen_pending_order = PendingOrder::of(queue.read(cx));
        let last_seen_decided_ids = DecidedIds::of(queue.read(cx));
        Self {
            focus_handle,
            link,
            queue,
            user_home,
            open_session: OpenSession::default(),
            last_seen_pending_order,
            last_seen_decided_ids,
            decision_drafts: HashMap::new(),
            diff_mode: DiffMode::Unified,
            sidebar_view: SidebarView::default(),
            sidebar_hidden: false,
            sidebar_width: SidebarWidth::default(),
            title_bar_press: TitleBarPress::default(),
            navigator_column: NavigatorColumn::default(),
            comments_column: CommentsColumn::default(),
            pointings_started: 0,
            find_bar: None,
            window_is_key: window.is_window_active(),
            read_countdown: ReadCountdown::default(),
            drawn_at_scale: window.scale_factor(),
            _rerender_as_time_passes: rerender_as_time_passes,
            _subscriptions: vec![
                rerender_on_link_change,
                rerender_on_queue_change,
                keeps_focus_within_the_window,
                recolors_found_matches,
                runs_read_countdown_while_key,
                remeasures_docs_at_a_new_scale,
            ],
        }
    }

    fn follow_scale_factor(&mut self, scale_factor: f32) {
        if self.drawn_at_scale == scale_factor {
            return;
        }
        self.drawn_at_scale = scale_factor;
        if let Some(doc) = self.shown_doc() {
            doc.remeasure_every_block();
        }
    }

    pub fn open(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if !self.open_session.open(id.clone()) {
            return;
        }
        self.read_countdown.opened(id.clone());
        self.determine_read_countdown(cx);
        self.list_an_open_decided_session_under_done(cx);
        cx.notify();
        let link = self.link.read(cx);
        let connected_before_fetch = link.times_connected();
        let fetched = link.fetch_session(id.clone());
        cx.spawn(async move |this, cx| {
            let loaded = match fetched.await {
                Ok(session) => {
                    let shown_lines = ShownLines::of(&session.summary);
                    let parsed = cx
                        .background_spawn(async move {
                            ParsedContent::parse(SessionContent::of(&session))
                        })
                        .await;
                    Ok((parsed, shown_lines))
                }
                Err(error) => {
                    tracing::warn!(%id, %error, "failed to load a session");
                    Err(LoadFailure::from(&error))
                }
            };
            this.update(cx, |this, cx| {
                this.settle_fetch(&id, loaded, connected_before_fetch, cx);
            })
        })
        .detach();
    }

    fn settle_fetch(
        &mut self,
        id: &SessionId,
        loaded: Result<(ParsedContent, ShownLines), LoadFailure>,
        connected_before_fetch: u64,
        cx: &mut Context<Self>,
    ) {
        let reconnected_during_fetch =
            self.link.read(cx).times_connected() != connected_before_fetch;
        let diff_mode = self.diff_mode;
        let reviewed_files = self
            .decision_of(id, cx)
            .as_ref()
            .and_then(OpenDecision::reviewed_files)
            .cloned()
            .unwrap_or_default();
        let resolved = self
            .open_session
            .resolve(id, loaded, |(parsed, shown_lines)| {
                parsed.show(diff_mode, shown_lines, &reviewed_files, cx)
            });
        if resolved == Resolved::Shown && self.shown_doc_of(id).is_some() {
            let commented = self
                .open_decision(cx)
                .is_some_and(|decision| decision.has_doc_annotations());
            self.comments_column = self.comments_column.for_opened_session(commented);
        }
        self.follow_shown_doc_texts(cx);
        self.find_again(cx);
        self.load_doc_images(id, cx);
        if reconnected_during_fetch && self.open_session.id_waiting_for_daemon() == Some(id) {
            self.open(id.clone(), cx);
        }
    }

    fn load_doc_images(&mut self, id: &SessionId, cx: &mut Context<Self>) {
        let Some(doc) = self.shown_doc_of(id) else {
            return;
        };
        for name in doc.images_to_load() {
            let fetched = self
                .link
                .read(cx)
                .fetch_attachment(id.clone(), name.to_string());
            let id = id.clone();
            cx.spawn(async move |this, cx| {
                let fetched = fetched.await;
                if let Err(error) = &fetched {
                    tracing::warn!(%id, image = %name, %error, "failed to load an image");
                }
                let load = cx
                    .background_spawn(async move { ImageLoad::of(fetched) })
                    .await;
                this.update(cx, |this, cx| {
                    if let Some(doc) = this.shown_doc_of_mut(&id) {
                        doc.image_loaded(&name, load);
                        cx.notify();
                    }
                })
            })
            .detach();
        }
    }

    pub fn open_lightbox(
        &mut self,
        in_doc_order: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focused = window.focused(cx);
        let Some(lightbox) = self
            .shown_doc_mut()
            .and_then(|doc| doc.open_lightbox(in_doc_order))
        else {
            return;
        };
        lightbox.return_focus_to(focused);
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub fn close_lightbox(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dismiss_lightbox(window, cx) {
            cx.propagate();
        }
    }

    fn step_lightbox(&mut self, direction: StepDirection, cx: &mut Context<Self>) {
        let Some(doc) = self
            .shown_doc_mut()
            .filter(|doc| doc.lightboxed().is_some())
        else {
            cx.propagate();
            return;
        };
        if doc.step_lightbox(direction) {
            cx.notify();
        }
    }

    pub fn focus_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub fn dismiss_lightbox(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(closed) = self.shown_doc_mut().and_then(ShownDoc::close_lightbox) else {
            return false;
        };
        let focus = closed
            .returns_focus_to()
            .cloned()
            .unwrap_or_else(|| self.focus_handle.clone());
        window.focus(&focus, cx);
        cx.notify();
        true
    }

    pub fn choose_lightbox_tool(&mut self, tool: LightboxTool, cx: &mut Context<Self>) {
        let mode = self.lightbox_mode(cx);
        if let Some(lightbox) = self.shown_lightbox_mut() {
            lightbox.choose(tool, mode);
            cx.notify();
        }
    }

    pub fn press_in_lightbox(
        &mut self,
        position: Point<Pixels>,
        modifiers: Modifiers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mode = self.lightbox_mode(cx);
        let Some(lightbox) = self.shown_lightbox_mut() else {
            return;
        };
        match lightbox.press(position, modifiers, mode) {
            Press::OnImage => cx.notify(),
            Press::OutsideImage => {
                self.dismiss_lightbox(window, cx);
            }
        }
    }

    pub fn point_in_lightbox(&mut self, pointer: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        self.move_lightbox_pointer(cx, |lightbox| {
            lightbox.point_at(pointer);
            false
        });
    }

    pub fn drag_in_lightbox(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let mode = self.lightbox_mode(cx);
        self.move_lightbox_pointer(cx, |lightbox| lightbox.drag_to(position, mode));
    }

    fn move_lightbox_pointer(
        &mut self,
        cx: &mut Context<Self>,
        moved: impl FnOnce(&mut Lightbox) -> bool,
    ) {
        let shown = self.recorded_under_lightbox_pointer(cx);
        let Some(lightbox) = self.shown_lightbox_mut() else {
            return;
        };
        if moved(lightbox) || self.recorded_under_lightbox_pointer(cx) != shown {
            cx.notify();
        }
    }

    fn recorded_under_lightbox_pointer(&self, cx: &App) -> Option<usize> {
        let doc = self.shown_doc()?;
        let lightbox = doc.lightboxed()?;
        let decision = self.open_decision(cx);
        let recorded = decision.map_or_else(Vec::new, |decision| {
            decision.recorded_regions(doc.annotated())
        });
        lightbox.recorded_under_pointer(&recorded)
    }

    pub fn release_in_lightbox(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mode = self.lightbox_mode(cx);
        let Some(lightbox) = self.shown_lightbox_mut() else {
            return;
        };
        let released = lightbox.release(mode);
        cx.notify();
        match released {
            Release::Nothing => {}
            Release::Drew(region) => self.annotate_lightboxed_region(region, window, cx),
            Release::Clicked(at) => self.reopen_lightboxed_region_at(at, window, cx),
        }
    }

    fn annotate_lightboxed_region(
        &mut self,
        region: PixelRegion,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let anchor = self.shown_doc().and_then(|shown| {
            let lightbox = shown.lightboxed()?;
            DocAnchor::on_image_region(
                lightbox.block(),
                lightbox.image(),
                region,
                &shown.annotated().doc,
                &shown.annotated().path,
            )
        });
        let Some(anchor) = anchor else {
            return;
        };
        if self
            .annotate(DraftAnchor::Doc(anchor), window, cx)
            .is_some()
        {
            self.comments_column.show();
        }
    }

    fn reopen_lightboxed_region_at(
        &mut self,
        at: Point<f32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.decidable_session(cx) else {
            return;
        };
        let (Some(lightbox), Some(draft)) = (
            self.shown_doc().and_then(ShownDoc::lightboxed),
            self.decision_drafts.get(&id),
        ) else {
            return;
        };
        let Some(clicked) = draft
            .annotations()
            .iter()
            .rev()
            .find(|annotation| {
                annotation
                    .anchor()
                    .on_doc()
                    .and_then(|anchor| lightbox.region_of(anchor))
                    .is_some_and(|region| lightbox.fractions_of(region).contains(&at))
            })
            .map(|annotation| (annotation.id, annotation.is_saved()))
        else {
            return;
        };
        match clicked {
            (id, true) => self.edit_annotation(&id, window, cx),
            (id, false) => {
                if let Some(unsaved) = self.editable_annotation(&id, cx) {
                    let comment = unsaved.comment.focus_handle(cx);
                    window.focus(&comment, cx);
                }
            }
        }
    }

    fn lightbox_mode(&self, cx: &App) -> LightboxMode {
        LightboxMode::of(self.open_decision(cx).as_ref())
    }

    fn shown_lightbox_mut(&mut self) -> Option<&mut Lightbox> {
        self.shown_doc_mut()?.lightbox_mut()
    }

    fn shown_doc_mut(&mut self) -> Option<&mut ShownDoc> {
        match &mut self.open_session {
            OpenSession::Showing { content, .. } => content.shown_doc_mut(),
            _ => None,
        }
    }

    fn shown_doc_of(&self, id: &SessionId) -> Option<&ShownDoc> {
        match &self.open_session {
            OpenSession::Showing { id: shown, content } if shown == id => content.shown_doc(),
            _ => None,
        }
    }

    fn shown_doc_of_mut(&mut self, id: &SessionId) -> Option<&mut ShownDoc> {
        match &mut self.open_session {
            OpenSession::Showing { id: shown, content } if shown == id => content.shown_doc_mut(),
            _ => None,
        }
    }

    pub fn stage_verdict(&mut self, verdict: Verdict, cx: &mut Context<Self>) {
        let Some(id) = self.decidable_session(cx) else {
            return;
        };
        if let Some(draft) = self.decision_drafts.get_mut(&id) {
            draft.stage_verdict(verdict);
            cx.notify();
        }
    }

    pub fn decide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.decidable_session(cx) else {
            return;
        };
        let Some(draft) = self.decision_drafts.get_mut(&id) else {
            return;
        };
        let ruling = match draft.begin_sending(cx) {
            Ok(ruling) => ruling,
            Err(Unsendable::AlreadySent) => return,
            Err(Unsendable::UnsavedAnnotation(unsaved)) => {
                return self.reveal_annotation(&unsaved, window, cx);
            }
        };
        self.dismiss_lightbox(window, cx);
        cx.notify();
        let decided = self.link.read(cx).decide(id.clone(), ruling);
        cx.spawn(async move |this, cx| {
            let outcome = decided.await;
            if let Err(error) = &outcome {
                tracing::warn!(%id, %error, "failed to decide a session");
            }
            this.update(cx, |this, cx| {
                if let Some(draft) = this.decision_drafts.get_mut(&id) {
                    draft.sent(outcome);
                }
                cx.notify();
            })
        })
        .detach();
    }

    pub fn mark(&mut self, id: SessionId, state: ReadState, cx: &mut Context<Self>) {
        self.read_countdown.stop_for(&id);
        let marked = self.link.read(cx).mark(id.clone(), state);
        cx.spawn(async move |_, _| {
            if let Err(error) = marked.await {
                tracing::warn!(%id, ?state, %error, "failed to mark a session");
            }
        })
        .detach();
    }

    pub fn annotate_ref(&mut self, doc_ref: DocRef, window: &mut Window, cx: &mut Context<Self>) {
        let anchor = self.shown_doc().and_then(|shown| {
            DocAnchor::of(doc_ref, &shown.annotated().doc, &shown.annotated().path)
        });
        let Some(anchor) = anchor else {
            return;
        };
        let Some(annotated) = self.annotate(DraftAnchor::Doc(anchor), window, cx) else {
            return;
        };
        self.reveal_in_comments_column(annotated);
    }

    fn reveal_in_comments_column(&mut self, card: AnnotationId) {
        if let Some(shown) = self.shown_doc() {
            shown.comments_list().reveal(card);
        }
        self.comments_column.show();
    }

    pub fn point_out_block(&mut self, block: usize, cx: &mut Context<Self>) {
        let Some(id) = self.open_session.open_id().cloned() else {
            return;
        };
        self.pointings_started += 1;
        let pointing = self.pointings_started;
        let Some(shown) = self.shown_doc_of_mut(&id) else {
            return;
        };
        BlockScroller::of(shown.block_list()).bring_block_into_view(block, Fit::Whole);
        let pointed_out = shown.point_out(block, pointing);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(BLOCK_POINTED_OUT_FOR).await;
            this.update(cx, |this, cx| {
                if this
                    .shown_doc_of_mut(&id)
                    .is_some_and(|shown| shown.stop_pointing_out(pointed_out))
                {
                    cx.notify();
                }
            })
        })
        .detach();
    }

    pub fn toggle_located_comments(&mut self, block: usize, cx: &mut Context<Self>) {
        let Some(shown) = self.shown_doc() else {
            return;
        };
        let list = shown.comments_list();
        if self.comments_column.is_hidden() {
            list.locate(block);
            self.comments_column.show();
        } else {
            list.toggle_located(block);
        }
        cx.notify();
    }

    fn annotate(
        &mut self,
        anchor: DraftAnchor,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnnotationId> {
        let id = self.decidable_session(cx)?;
        let draft = self.decision_drafts.get_mut(&id)?;
        cx.notify();
        let annotation = draft.annotate(anchor, window, cx)?;
        let comment = annotation.comment.focus_handle(cx);
        let annotated = annotation.id;
        window.focus(&comment, cx);
        Some(annotated)
    }

    pub(crate) fn shown_doc(&self) -> Option<&ShownDoc> {
        match &self.open_session {
            OpenSession::Showing { content, .. } => content.shown_doc(),
            _ => None,
        }
    }

    fn shown_diff(&self) -> Option<&ReviewDiff> {
        match &self.open_session {
            OpenSession::Showing { content, .. } => content.shown_diff(),
            _ => None,
        }
    }

    pub fn shown_file_tree(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let review = self.shown_diff()?;
        let reviewed_files = self
            .open_decision(cx)
            .as_ref()
            .and_then(OpenDecision::reviewed_files);
        Some(file_tree(review, reviewed_files, self.navigator_column, cx))
    }

    pub fn shown_diff_body(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let review = self.shown_diff()?;
        Some(diff::diff(review, self.open_decision(cx).as_ref(), cx))
    }

    fn shown_diff_mut(&mut self) -> Option<&mut ReviewDiff> {
        match &mut self.open_session {
            OpenSession::Showing { content, .. } => content.shown_diff_mut(),
            _ => None,
        }
    }

    pub fn mark_file_reviewed(
        &mut self,
        path: SharedString,
        reviewed: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.decidable_session(cx) else {
            return;
        };
        let Some(draft) = self.decision_drafts.get_mut(&id) else {
            return;
        };
        if !draft.mark_file_reviewed(path.clone(), reviewed) {
            return;
        }
        if let Some(review) = self.shown_diff() {
            review.set_files_collapsed([path], reviewed, cx);
        }
        cx.notify();
    }

    pub fn toggle_review_description(&mut self, cx: &mut Context<Self>) {
        if let OpenSession::Showing {
            content:
                ShownContent::Review {
                    description: Some(description),
                    ..
                },
            ..
        } = &mut self.open_session
        {
            description.toggle();
            cx.notify();
        }
    }

    pub fn toggle_overall_comment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.decidable_session(cx) else {
            return;
        };
        let Some(draft) = self.decision_drafts.get_mut(&id) else {
            return;
        };
        draft.toggle_overall_comment();
        if draft.is_overall_comment_revealed() {
            let comment = draft.overall_comment().focus_handle(cx);
            window.focus(&comment, cx);
        }
        cx.notify();
    }

    pub fn show_diffs_as(&mut self, mode: DiffMode, cx: &mut Context<Self>) {
        self.diff_mode = mode;
        if let Some(review) = self.shown_diff() {
            review.show_as(mode, cx);
        }
        cx.notify();
    }

    pub fn show_in_sidebar(&mut self, view: SidebarView, cx: &mut Context<Self>) {
        self.sidebar_view = view;
        if view == SidebarView::Pending && self.open_session_is_decided(cx) {
            self.close_open_session();
        }
        cx.notify();
    }

    fn list_an_open_decided_session_under_done(&mut self, cx: &mut Context<Self>) {
        if self.sidebar_view == SidebarView::Pending && self.open_session_is_decided(cx) {
            self.show_in_sidebar(SidebarView::Done, cx);
        }
    }

    fn open_session_is_decided(&self, cx: &App) -> bool {
        self.open_session
            .open_id()
            .is_some_and(|open| self.queue.read(cx).decision(open).is_some())
    }

    pub fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        if self.open_session.open_id().is_none() {
            return;
        }
        self.sidebar_hidden = !self.sidebar_hidden;
        cx.notify();
    }

    pub(super) fn title_bar_press(&mut self) -> &mut TitleBarPress {
        &mut self.title_bar_press
    }

    pub fn resize_sidebar(&mut self, width: SidebarWidth, cx: &mut Context<Self>) {
        if self.sidebar_width != width {
            self.sidebar_width = width;
            cx.notify();
        }
    }

    pub fn toggle_navigator(&mut self, cx: &mut Context<Self>) {
        self.navigator_column.toggle();
        cx.notify();
    }

    pub fn resize_navigator(&mut self, width: NavigatorWidth, cx: &mut Context<Self>) {
        if self.navigator_column.width() != width {
            self.navigator_column.set_width(width);
            cx.notify();
        }
    }

    pub fn toggle_comments(&mut self, cx: &mut Context<Self>) {
        self.comments_column.toggle();
        cx.notify();
    }

    pub fn resize_comments(&mut self, width: CommentsWidth, cx: &mut Context<Self>) {
        if self.comments_column.width() != width {
            self.comments_column.set_width(width);
            cx.notify();
        }
    }

    pub fn open_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open_session.open_id().is_none() {
            return;
        }
        let selected_text = TextSelection::selected_text(window, cx);
        let prefill = query_from_selection(&selected_text);
        if prefill.is_some() {
            TextSelection::clear(window, cx);
        }
        self.dismiss_lightbox(window, cx);
        let bar = match &mut self.find_bar {
            Some(bar) => bar,
            None => self.find_bar.insert(FindBar::new(window, cx)),
        };
        bar.open(prefill, window, cx);
        self.find_again(cx);
    }

    pub fn find_again(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let Some(bar) = self.find_bar.as_ref().filter(|bar| bar.is_open()) else {
            return;
        };
        let query = bar.query(cx);
        if let Some(findable) = self.shown_findable_mut() {
            findable.find(&query, cx);
        }
    }

    fn find_again_once_a_text_changed(&mut self, doc_ref: DocRef, cx: &mut Context<Self>) {
        let Some(query) = self
            .find_bar
            .as_ref()
            .filter(|bar| bar.is_open())
            .map(|bar| bar.query(cx))
        else {
            return;
        };
        if let Some(doc) = self.shown_doc_mut()
            && doc.text_changed_since_searched(doc_ref, cx)
        {
            doc.find_in_place(&query, cx);
            cx.notify();
        }
    }

    fn follow_shown_doc_texts(&mut self, cx: &mut Context<Self>) {
        if let Some(doc) = self.shown_doc_mut() {
            doc.follow_texts_once(|doc_ref, text| {
                cx.observe(text, move |this, _, cx| {
                    if let Some(doc) = this.shown_doc_mut() {
                        doc.remeasure_if_text_changed(doc_ref, cx);
                    }
                    this.find_again_once_a_text_changed(doc_ref, cx)
                })
            });
        }
    }

    pub fn step_match(&mut self, direction: StepDirection, cx: &mut Context<Self>) {
        if !self.find_bar.as_ref().is_some_and(FindBar::is_open) {
            return;
        }
        if let Some(findable) = self.shown_findable_mut() {
            findable.step(direction, cx);
            cx.notify();
        }
    }

    pub fn toggle_find_match_case(&mut self, cx: &mut Context<Self>) {
        if let Some(bar) = &mut self.find_bar {
            bar.toggle_match_case();
            self.find_again(cx);
        }
    }

    pub fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dismiss_find(window, cx) {
            cx.propagate();
        }
    }

    pub fn dismiss_find(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(bar) = self.find_bar.as_mut().filter(|bar| bar.is_open()) else {
            return false;
        };
        bar.close();
        if let Some(findable) = self.shown_findable_mut() {
            findable.clear_matches(cx);
        }
        self.focus_window(window, cx);
        true
    }

    fn shown_findable(&self) -> Option<&dyn Findable> {
        match &self.open_session {
            OpenSession::Showing { content, .. } => content.findable(),
            _ => None,
        }
    }

    fn shown_findable_mut(&mut self) -> Option<&mut dyn Findable> {
        match &mut self.open_session {
            OpenSession::Showing { content, .. } => content.findable_mut(),
            _ => None,
        }
    }

    fn reveal_annotation(
        &mut self,
        annotation: &AnnotationId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_lightbox(window, cx);
        let Some(id) = self.decidable_session(cx) else {
            return;
        };
        let Some(draft) = self.decision_drafts.get(&id) else {
            return;
        };
        let Some(unsaved) = draft
            .annotations()
            .iter()
            .find(|annotation_draft| annotation_draft.id == *annotation)
        else {
            return;
        };
        let comment = unsaved.comment.focus_handle(cx);
        match unsaved.anchor() {
            DraftAnchor::Diff(lines) => {
                let last_line = lines.last_line().clone();
                if let Some(review) = self.shown_diff() {
                    review
                        .state()
                        .clone()
                        .update(cx, |state, cx| state.scroll_to_line(last_line, cx));
                }
            }
            DraftAnchor::Doc(_) => self.reveal_in_comments_column(*annotation),
        }
        window.focus(&comment, cx);
        cx.notify();
    }

    pub fn save_annotation(
        &mut self,
        annotation: &AnnotationId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(annotation_draft) = self.editable_annotation(annotation, cx)
            && annotation_draft.save(cx)
        {
            self.focus_window(window, cx);
        }
    }

    pub fn edit_annotation(
        &mut self,
        annotation: &AnnotationId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(annotation_draft) = self.editable_annotation(annotation, cx) else {
            return;
        };
        if annotation_draft.edit(cx) {
            let comment = annotation_draft.comment.focus_handle(cx);
            window.focus(&comment, cx);
            cx.notify();
        }
    }

    pub fn cancel_annotation(
        &mut self,
        annotation: &AnnotationId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(annotation_draft) = self.editable_annotation(annotation, cx) else {
            return;
        };
        match annotation_draft.cancel() {
            Cancelled::Nothing => {}
            Cancelled::Discard => {
                self.remove_annotation(annotation, cx);
                self.focus_window(window, cx);
            }
            Cancelled::Restore(saved) => {
                annotation_draft
                    .comment
                    .clone()
                    .update(cx, |comment, cx| comment.set_value(saved, window, cx));
                cx.notify();
            }
        }
    }

    pub fn leave_annotation_comment(
        &mut self,
        annotation: &AnnotationId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_fresh_and_blank = self
            .editable_annotation(annotation, cx)
            .is_some_and(|annotation_draft| annotation_draft.is_fresh_and_blank(cx));
        if is_fresh_and_blank {
            self.cancel_annotation(annotation, window, cx);
        } else {
            self.focus_window(window, cx);
        }
    }

    fn editable_annotation(
        &mut self,
        annotation: &AnnotationId,
        cx: &App,
    ) -> Option<&mut AnnotationDraft> {
        let id = self.decidable_session(cx)?;
        self.decision_drafts
            .get_mut(&id)?
            .annotation_mut(annotation)
    }

    pub fn remove_annotation(&mut self, annotation: &AnnotationId, cx: &mut Context<Self>) {
        let Some(id) = self.decidable_session(cx) else {
            return;
        };
        if let Some(draft) = self.decision_drafts.get_mut(&id) {
            draft.remove_annotation(annotation);
            cx.notify();
        }
    }

    fn open_decision<'a>(&'a self, cx: &'a App) -> Option<OpenDecision<'a>> {
        match &self.open_session {
            OpenSession::Showing { id, .. } => self.decision_of(id, cx),
            _ => None,
        }
    }

    fn decision_of<'a>(&'a self, id: &SessionId, cx: &'a App) -> Option<OpenDecision<'a>> {
        let queue = self.queue.read(cx);
        if queue.is_pending(id) {
            self.decision_drafts.get(id).map(OpenDecision::Drafting)
        } else {
            queue.decision(id).map(OpenDecision::Decided)
        }
    }

    fn label_reviewed_files_in_the_file_tree(&self, cx: &mut App) {
        let Some(source) = self.shown_diff().map(ReviewDiff::file_tree_source) else {
            return;
        };
        let nothing_reviewed = ReviewedFiles::default();
        let open_decision = self.open_decision(cx);
        let reviewed_files = open_decision
            .as_ref()
            .and_then(OpenDecision::reviewed_files)
            .unwrap_or(&nothing_reviewed);
        if source.labels_reviewed(reviewed_files) {
            return;
        }
        let reviewed_files = reviewed_files.clone();
        source.label_reviewed(reviewed_files, cx);
    }

    fn show_every_carried_line_once_decided(&self, cx: &mut App) {
        let decided = matches!(self.open_decision(cx), Some(OpenDecision::Decided(_)));
        if decided && let Some(review) = self.shown_diff() {
            review.show_every_carried_line_from_the_top(cx);
        }
    }

    fn decidable_session(&self, cx: &App) -> Option<SessionId> {
        match &self.open_session {
            OpenSession::Showing { id, .. } if self.queue.read(cx).is_pending(id) => {
                Some(id.clone())
            }
            _ => None,
        }
    }

    fn follow_open_session_out_of_pending(&mut self, cx: &mut Context<Self>) {
        let pending_order = PendingOrder::of(self.queue.read(cx));
        let open = self.open_session.open_id();
        let open_left_pending = open.is_some_and(|open| {
            self.last_seen_pending_order.contains(open) && !pending_order.contains(open)
        });
        let replacement = open
            .and_then(|open| {
                self.last_seen_pending_order
                    .replacement_for(open, &pending_order)
            })
            .cloned();
        self.last_seen_pending_order = pending_order;
        if !open_left_pending {
            return;
        }
        match replacement {
            Some(next) => self.open(next, cx),
            None => self.close_open_session(),
        }
    }

    fn close_open_session_once_pruned(&mut self, cx: &mut Context<Self>) {
        let decided = DecidedIds::of(self.queue.read(cx));
        let open_was_pruned = self.open_session.open_id().is_some_and(|open| {
            self.last_seen_decided_ids.contains(open) && !decided.contains(open)
        });
        self.last_seen_decided_ids = decided;
        if open_was_pruned {
            self.close_open_session();
        }
    }

    fn is_sidebar_hidden(&self) -> bool {
        self.sidebar_hidden && self.open_session.open_id().is_some()
    }

    fn is_pending_and_unread(&self, id: &SessionId, cx: &App) -> bool {
        self.queue
            .read(cx)
            .summary(id)
            .is_some_and(|session| ReadState::of(session) == Some(ReadState::Unread))
    }

    fn determine_read_countdown(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.read_countdown.undetermined() {
            let Some(summary) = self.queue.read(cx).summary(id) else {
                return;
            };
            self.read_countdown.determined(ReadState::of(summary));
        }
        self.run_read_countdown(cx);
    }

    fn run_read_countdown(&mut self, cx: &mut Context<Self>) {
        if !self.window_is_key {
            return;
        }
        let Some(id) = self.read_countdown.waiting_to_run().cloned() else {
            return;
        };
        let countdown = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(READ_AFTER).await;
            let _ignored_once_the_window_is_gone =
                this.update(cx, |this, cx| this.read_countdown_elapsed(id, cx));
        });
        self.read_countdown.run(countdown);
    }

    fn read_countdown_elapsed(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if !self.read_countdown.elapse(&id) {
            return;
        }
        let still_open = self.open_session.open_id() == Some(&id);
        if still_open && self.is_pending_and_unread(&id, cx) {
            self.mark(id, ReadState::Read, cx);
        }
    }

    fn close_open_session(&mut self) {
        self.read_countdown.stop();
        self.open_session.close();
        self.sidebar_hidden = false;
        if let Some(bar) = &mut self.find_bar {
            bar.close();
        }
    }

    fn retry_session_waiting_for_daemon(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.open_session.id_waiting_for_daemon() {
            self.open(id.clone(), cx);
        }
    }
}

impl Render for QueueWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar_hidden = self.is_sidebar_hidden();
        let title_bar_rows = TitleBarRows::placed(sidebar_hidden, window);
        let sidebar = (!sidebar_hidden).then(|| {
            sidebar::sidebar(
                self.link.read(cx).connection(),
                SidebarSessions {
                    queue: self.queue.read(cx),
                    open_id: self.open_session.open_id(),
                },
                self.user_home.as_deref(),
                self.sidebar_view,
                self.sidebar_width,
                title_bar_rows.sidebar,
                cx,
            )
        });
        if let Some(review) = self.shown_diff_mut() {
            review.prepare_file_filter(window, cx);
            review.prepare_panes(cx);
            review.follow_line_selection_gestures_once(|line_selection_gestures| {
                LineSelectionGestureFollowers {
                    _annotate: cx.subscribe_in(
                        line_selection_gestures,
                        window,
                        |this, _, LineSelectionFinished(anchor), window, cx| {
                            this.annotate(DraftAnchor::Diff(anchor.clone()), window, cx);
                        },
                    ),
                }
            });
        }
        let decidable = self.decidable_session(cx);
        if let Some(id) = &decidable
            && !self.decision_drafts.contains_key(id)
        {
            let draft = DecisionDraft::new(window, cx);
            self.decision_drafts.insert(id.clone(), draft);
        }
        self.show_every_carried_line_once_decided(cx);
        self.label_reviewed_files_in_the_file_tree(cx);
        let open_decision = self.open_decision(cx);
        let shown_session = match &self.open_session {
            OpenSession::Showing { id, content } => self
                .queue
                .read(cx)
                .summary(id)
                .map(|session| (session, content)),
            _ => None,
        };
        let header = self.open_session.open_id().map(|_| {
            let sidebar_toggle = sidebar::sidebar_toggle(sidebar_hidden, cx);
            match shown_session {
                Some((session, content)) => {
                    let diff_mode = content.shown_diff().is_some().then_some(self.diff_mode);
                    session_header(
                        session,
                        self.user_home.as_deref(),
                        sidebar_toggle,
                        title_bar_rows.content,
                        diff_mode,
                        open_decision.as_ref(),
                        cx,
                    )
                }
                None => header_without_summary(sidebar_toggle, title_bar_rows.content, cx),
            }
        });
        let shown_find_bar = self
            .find_bar
            .as_ref()
            .filter(|bar| bar.is_open() && self.open_session.open_id().is_some())
            .map(|bar| {
                let count = self
                    .shown_findable()
                    .and_then(|findable| findable.match_count());
                bar.render(count, cx).into_any_element()
            });
        let content = content::content_pane(
            ContentSessions {
                open: &self.open_session,
                queue: self.queue.read(cx),
                listed: self.sidebar_view,
            },
            self.link.read(cx).connection(),
            open_decision.as_ref(),
            ContentColumns {
                navigator: self.navigator_column,
                comments: self.comments_column,
            },
            shown_find_bar,
            window.scale_factor(),
            cx,
        );
        let theme = cx.theme();
        div()
            .size_full()
            .key_context(QUEUE_WINDOW_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &Find, window, cx| this.open_find(window, cx)))
            .on_action(cx.listener(|this, _: &CloseFind, window, cx| this.close_find(window, cx)))
            .on_action(
                cx.listener(|this, _: &CloseLightbox, window, cx| this.close_lightbox(window, cx)),
            )
            .on_action(cx.listener(|this, _: &PreviousImage, _, cx| {
                this.step_lightbox(StepDirection::Previous, cx)
            }))
            .on_action(
                cx.listener(|this, _: &NextImage, _, cx| {
                    this.step_lightbox(StepDirection::Next, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &FindNext, _, cx| this.step_match(StepDirection::Next, cx)),
            )
            .on_action(cx.listener(|this, _: &FindPrevious, _, cx| {
                this.step_match(StepDirection::Previous, cx)
            }))
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .children(sidebar)
            .child(
                div()
                    .flex_1()
                    .min_w(NARROWEST_OPEN_SESSION)
                    .h_full()
                    .flex()
                    .flex_col()
                    .children(header)
                    .child(content),
            )
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::ThemeMode;
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        InputEvent, Modifiers, MouseMoveEvent, Role, ScrollDelta, ScrollEvent, TestAppContext,
        WindowHandle, point,
    };
    use obelus_client::{Client, ConnectOptions};
    use obelus_protocol::test_support::{
        PATCH_SNAPSHOT, annotate_decision, annotate_filing, annotate_session, decided,
        review_filing, review_session, session_id, summary,
    };
    use obelus_protocol::{
        AttachmentData, AttachmentDeclaration, AttachmentKind, ErrorCode, Event, NewSession,
        Ruling, Verdict,
    };
    use obelusd::test_support::TestDaemon;

    use super::*;
    use crate::test_support::{RECONNECT_INTERVAL, poll_until, wait_until};
    use crate::ui::file_filter::FileFilter;
    use crate::ui::find_query::{FindQuery, MatchCase};
    use crate::ui::matches::MatchCount;
    use crate::ui::review_panes::renders;
    use crate::ui::shown_doc::ContentRef;
    use crate::ui::sidebar::session_row_id;
    use crate::ui::title_bar::{
        CONTENT_TITLE_BAR_ID, SIDEBAR_TITLE_BAR_ID, TITLE_BAR_ROW_HEIGHT, TRAFFIC_LIGHTS_CLEARANCE,
    };
    use obelus_diff::test_support::diff_file_id;

    fn queue_window(daemon: &TestDaemon, cx: &mut TestAppContext) -> WindowHandle<QueueWindow> {
        queue_window_and_its_queue(daemon, cx).0
    }

    fn queue_window_and_its_queue(
        daemon: &TestDaemon,
        cx: &mut TestAppContext,
    ) -> (WindowHandle<QueueWindow>, Entity<SessionQueue>) {
        cx.executor().allow_parking();
        cx.update(gpui_kit::init);
        cx.update(obelus_diff::init);
        let queue = cx.new(|_| SessionQueue::default());
        let link = cx
            .update(|cx| {
                Link::follow(
                    daemon.home().socket(),
                    RECONNECT_INTERVAL,
                    queue.clone(),
                    cx,
                )
            })
            .unwrap();
        let window =
            cx.add_window(|window, cx| QueueWindow::new(link, queue.clone(), None, window, cx));
        (window, queue)
    }

    fn file(daemon: &TestDaemon, title: &str) -> SessionId {
        file_session(daemon, annotate_session(title, "/repo"))
    }

    fn file_session(daemon: &TestDaemon, session: NewSession) -> SessionId {
        Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
            .unwrap()
            .create(session)
            .unwrap()
    }

    fn keep_pending_only(
        queue: &Entity<SessionQueue>,
        daemon: &TestDaemon,
        staying: &[&SessionId],
        cx: &mut TestAppContext,
    ) {
        let still_pending: Vec<_> =
            Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
                .unwrap()
                .list()
                .unwrap()
                .into_iter()
                .filter(|session| staying.contains(&&session.metadata.id))
                .collect();
        queue.update(cx, |queue, cx| {
            queue.replace(still_pending);
            cx.notify();
        });
    }

    fn open_and_show(cx: &mut TestAppContext, window: WindowHandle<QueueWindow>, id: &SessionId) {
        window
            .update(cx, |window, _, cx| window.open(id.clone(), cx))
            .unwrap();
        wait_for(
            cx,
            window,
            "the session is shown",
            |open| matches!(open, OpenSession::Showing { id: shown, .. } if shown == id),
        );
    }

    #[track_caller]
    fn wait_until_listed(cx: &mut TestAppContext, queue: &Entity<SessionQueue>, count: usize) {
        let waited = poll_until(&format!("at least {count} sessions are pending"), || {
            cx.run_until_parked();
            Ok(queue.read_with(cx, |queue, _| queue.pending_count()) >= count)
        });
        if let Err(error) = waited {
            panic!("{error:#}");
        }
    }

    #[track_caller]
    fn wait_until_decided(cx: &mut TestAppContext, queue: &Entity<SessionQueue>, id: &SessionId) {
        let waited = poll_until("the session's decision is listed", || {
            cx.run_until_parked();
            Ok(queue.read_with(cx, |queue, _| queue.decision(id).is_some()))
        });
        if let Err(error) = waited {
            panic!("{error:#}");
        }
    }

    #[track_caller]
    fn wait_for(
        cx: &mut TestAppContext,
        window: WindowHandle<QueueWindow>,
        what: &str,
        condition: impl Fn(&OpenSession<ShownContent>) -> bool,
    ) {
        let waited = poll_until(what, || {
            cx.run_until_parked();
            window.read_with(cx, |window, _| condition(&window.open_session))
        });
        if let Err(error) = waited {
            panic!("{error:#}");
        }
    }

    #[gpui_kit::test]
    fn a_session_opened_before_the_queue_lists_it_is_marked_read_once_listed_unread(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let id = file(&daemon, "Spec");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        let listed = queue.read_with(cx, |queue, _| queue.summary(&id).cloned().unwrap());
        window
            .update(cx, |_, window, _| window.activate_window())
            .unwrap();
        queue.update(cx, |queue, cx| {
            queue.replace(Vec::new());
            cx.notify();
        });

        window
            .update(cx, |window, _, cx| window.open(id.clone(), cx))
            .unwrap();
        queue.update(cx, |queue, cx| {
            queue.replace(vec![listed]);
            cx.notify();
        });
        cx.executor().advance_clock(READ_AFTER);
        cx.run_until_parked();

        let mut client =
            Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
                .unwrap();
        let waited = poll_until("the session is marked read", || {
            cx.run_until_parked();
            Ok(client
                .list()?
                .first()
                .is_some_and(|session| session.read_at.is_some()))
        });
        if let Err(error) = waited {
            panic!("{error:#}");
        }
    }

    #[gpui_kit::test]
    fn a_session_that_could_not_load_is_fetched_again_once_the_daemon_is_back(
        cx: &mut TestAppContext,
    ) {
        let mut daemon = TestDaemon::start();
        let id =
            Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
                .unwrap()
                .create(annotate_session("Spec", "/repo"))
                .unwrap();
        daemon.stop();
        let window = queue_window(&daemon, cx);

        window
            .update(cx, |window, _, cx| window.open(id.clone(), cx))
            .unwrap();
        wait_for(cx, window, "the session is unavailable", |open| {
            matches!(open, OpenSession::Unavailable { .. })
        });

        daemon.restart();

        wait_for(
            cx,
            window,
            "the session is fetched again",
            |open| match open {
                OpenSession::Showing { id: shown, .. } => *shown == id,
                OpenSession::Unavailable {
                    failure:
                        LoadFailure::Rejected {
                            code: ErrorCode::UnknownSession,
                            ..
                        },
                    ..
                } => true,
                OpenSession::Unavailable { .. } => false,
                OpenSession::Nothing | OpenSession::Loading { .. } => false,
            },
        );
    }

    #[gpui_kit::test]
    fn a_decided_session_opened_before_the_queue_arrives_is_listed_under_done(
        cx: &mut TestAppContext,
    ) {
        let mut unreachable_daemon = TestDaemon::start();
        unreachable_daemon.stop();
        let (window, queue) = queue_window_and_its_queue(&unreachable_daemon, cx);
        let id = session_id("ob-aaaaa1");
        let sidebar_view = |cx: &mut TestAppContext| {
            window
                .read_with(cx, |window, _| window.sidebar_view)
                .unwrap()
        };

        window
            .update(cx, |window, _, cx| window.open(id.clone(), cx))
            .unwrap();
        assert_eq!(sidebar_view(cx), SidebarView::Pending);

        queue.update(cx, |queue, cx| {
            queue.replace(vec![decided(
                summary(
                    id.as_str(),
                    "2026-11-29T10:00:00Z",
                    annotate_filing("Plan", "/repo"),
                ),
                annotate_decision("2026-11-29T11:00:00Z"),
            )]);
            cx.notify();
        });
        cx.run_until_parked();

        assert_eq!(sidebar_view(cx), SidebarView::Done);
    }

    fn begin_fetch(cx: &mut TestAppContext, window: WindowHandle<QueueWindow>, id: &SessionId) {
        window
            .update(cx, |window, _, _| {
                let _ = window.open_session.open(id.clone());
            })
            .unwrap();
    }

    fn settle_fetch_the_daemon_dropped(
        cx: &mut TestAppContext,
        window: WindowHandle<QueueWindow>,
        id: &SessionId,
        connections_since_fetch: u64,
    ) {
        window
            .update(cx, |window, _, cx| {
                let connected_before_fetch =
                    window.link.read(cx).times_connected() - connections_since_fetch;
                window.settle_fetch(
                    id,
                    Err(LoadFailure::DaemonGone {
                        reason: "obelusd closed the connection".to_owned(),
                    }),
                    connected_before_fetch,
                    cx,
                );
            })
            .unwrap();
    }

    fn open_session_waits_for_daemon(
        cx: &mut TestAppContext,
        window: WindowHandle<QueueWindow>,
        id: &SessionId,
    ) -> bool {
        window
            .read_with(cx, |window, _| {
                window.open_session.id_waiting_for_daemon() == Some(id)
            })
            .unwrap()
    }

    #[gpui_kit::test]
    fn a_fetch_that_could_not_reach_the_daemon_across_a_reconnect_is_fetched_again(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let id = file(&daemon, "Spec");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);

        begin_fetch(cx, window, &id);
        settle_fetch_the_daemon_dropped(cx, window, &id, 1);

        wait_for(
            cx,
            window,
            "the session is fetched again",
            |open| matches!(open, OpenSession::Showing { id: shown, .. } if *shown == id),
        );
    }

    #[gpui_kit::test]
    fn a_fetch_the_daemon_dropped_with_no_reconnect_since_waits_for_one(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let id = file(&daemon, "Spec");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);

        begin_fetch(cx, window, &id);
        settle_fetch_the_daemon_dropped(cx, window, &id, 0);

        assert!(open_session_waits_for_daemon(cx, window, &id));
    }

    #[gpui_kit::test]
    fn a_stale_fetch_settling_across_a_reconnect_leaves_the_open_session_alone(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let stale = file(&daemon, "Stale");
        let open = file(&daemon, "Open");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 2);
        begin_fetch(cx, window, &stale);
        begin_fetch(cx, window, &open);
        settle_fetch_the_daemon_dropped(cx, window, &open, 0);

        settle_fetch_the_daemon_dropped(cx, window, &stale, 1);

        assert!(open_session_waits_for_daemon(cx, window, &open));
    }

    #[gpui_kit::test]
    fn a_fetch_the_daemon_dropped_while_the_link_is_up_says_why(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let id = file(&daemon, "Spec");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);

        begin_fetch(cx, window, &id);
        settle_fetch_the_daemon_dropped(cx, window, &id, 0);
        cx.run_until_parked();

        cx.update_window(window.into(), |_, window, cx| {
            window.render_frame(cx);
            assert!(window.try_find("session-waiting-for-obelusd").is_none());
            assert_eq!(
                window.find("session-unavailable").label(),
                Some("obelusd closed the connection")
            );
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn the_next_pending_session_opens_when_the_open_one_stops_pending(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let staying = file(&daemon, "Staying");
        let leaving = file(&daemon, "Leaving");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 2);
        open_and_show(cx, window, &leaving);

        keep_pending_only(&queue, &daemon, &[&staying], cx);

        wait_for(
            cx,
            window,
            "the staying session is shown",
            |open| matches!(open, OpenSession::Showing { id, .. } if *id == staying),
        );
    }

    #[gpui_kit::test]
    fn a_session_filed_while_nothing_is_open_is_followed_once_it_stops_pending(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let staying = file(&daemon, "Staying");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        let leaving = file(&daemon, "Leaving");
        wait_until_listed(cx, &queue, 2);
        open_and_show(cx, window, &leaving);

        keep_pending_only(&queue, &daemon, &[&staying], cx);

        wait_for(
            cx,
            window,
            "the staying session is shown",
            |open| matches!(open, OpenSession::Showing { id, .. } if *id == staying),
        );
    }

    #[gpui_kit::test]
    fn nothing_is_open_once_the_last_pending_session_stops_pending(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let leaving = file(&daemon, "Leaving");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        open_and_show(cx, window, &leaving);

        keep_pending_only(&queue, &daemon, &[], cx);

        wait_for(cx, window, "nothing is open", |open| {
            matches!(open, OpenSession::Nothing)
        });
    }

    #[gpui_kit::test]
    fn a_session_that_first_appears_as_the_open_one_leaves_is_not_opened_in_its_place(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let leaving = file(&daemon, "Leaving");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        open_and_show(cx, window, &leaving);

        queue.update(cx, |queue, cx| {
            queue.replace([summary(
                "ob-zzzzz1",
                "2026-11-29T10:00:00Z",
                annotate_filing("Filed since", "/repo"),
            )]);
            cx.notify();
        });

        assert!(queue.read_with(cx, |queue, _| queue.is_pending(&session_id("ob-zzzzz1"))));
        wait_for(cx, window, "nothing is open", |open| {
            matches!(open, OpenSession::Nothing)
        });
    }

    fn staged_verdict(
        cx: &mut TestAppContext,
        window: WindowHandle<QueueWindow>,
        id: &SessionId,
    ) -> Verdict {
        window
            .read_with(cx, |window, _| window.decision_drafts[id].staged_verdict())
            .unwrap()
    }

    fn render_so_the_decision_draft_exists(
        cx: &mut TestAppContext,
        window: WindowHandle<QueueWindow>,
    ) {
        cx.update_window(window.into(), |_, window, cx| window.render_frame(cx))
            .unwrap();
    }

    #[gpui_kit::test]
    fn a_verdict_cannot_be_staged_while_the_decision_is_sending(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let id = file(&daemon, "Spec");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        open_and_show(cx, window, &id);
        render_so_the_decision_draft_exists(cx, window);
        window
            .update(cx, |window, _, cx| {
                window.stage_verdict(Verdict::ChangesRequested, cx)
            })
            .unwrap();
        assert_eq!(staged_verdict(cx, window, &id), Verdict::ChangesRequested);

        window
            .update(cx, |window, _, cx| {
                window
                    .decision_drafts
                    .get_mut(&id)
                    .unwrap()
                    .begin_sending(cx)
                    .unwrap();
                window.stage_verdict(Verdict::Dismissed, cx);
            })
            .unwrap();

        assert_eq!(staged_verdict(cx, window, &id), Verdict::ChangesRequested);
    }

    const LONG_FILE_PATCH: &str = include_str!("../../tests/fixtures/long-file.patch");
    const LONG_FILE: &str = "src/long.rs";

    fn open_long_review(cx: &mut TestAppContext) -> (TestDaemon, WindowHandle<QueueWindow>) {
        let daemon = TestDaemon::start();
        let id =
            Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
                .unwrap()
                .create(NewSession {
                    filing: review_filing("Review", "/repo"),
                    snapshot: LONG_FILE_PATCH.to_owned(),
                    description: None,
                    attachments: Vec::new(),
                })
                .unwrap();
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        open_and_show(cx, window, &id);
        render_so_the_decision_draft_exists(cx, window);
        draw_as_the_app_draws(cx, window);
        (daemon, window)
    }

    fn draw_as_the_app_draws(cx: &mut TestAppContext, window: WindowHandle<QueueWindow>) {
        cx.run_until_parked();
        cx.update_window(window.into(), |_, window, cx| window.draw(cx).clear(cx))
            .unwrap();
    }

    fn file_tree_renders_drawing_after(
        cx: &mut TestAppContext,
        window: WindowHandle<QueueWindow>,
        change: impl FnOnce(&mut QueueWindow, &mut Window, &mut Context<QueueWindow>),
    ) -> usize {
        let before = renders::of_file_tree();
        window.update(cx, change).unwrap();
        draw_as_the_app_draws(cx, window);
        renders::of_file_tree() - before
    }

    fn file_tree_shows(
        cx: &mut TestAppContext,
        window: WindowHandle<QueueWindow>,
        id: &'static str,
    ) -> bool {
        cx.update_window(window.into(), |_, window, _| {
            window.within("file-tree").try_find(id).is_some()
        })
        .unwrap()
    }

    fn top_of_line(
        cx: &mut TestAppContext,
        window: WindowHandle<QueueWindow>,
        line: u32,
    ) -> Pixels {
        cx.update_window(window.into(), |_, window, _| {
            window
                .find_by_label(&format!("Select Modified line {line}"))
                .bounds()
                .top()
        })
        .unwrap()
    }

    fn point_at_the_diff(
        cx: &mut TestAppContext,
        window: WindowHandle<QueueWindow>,
    ) -> Point<Pixels> {
        let center = cx
            .update_window(window.into(), |_, window, cx| {
                let center = window.find("diff-body").bounds().center();
                window.dispatch_event(
                    MouseMoveEvent {
                        position: center,
                        pressed_button: None,
                        modifiers: Modifiers::default(),
                    }
                    .to_platform_input(),
                    cx,
                );
                center
            })
            .unwrap();
        draw_as_the_app_draws(cx, window);
        center
    }

    #[gpui_kit::test]
    fn scrolling_the_diff_does_not_redraw_the_file_tree(cx: &mut TestAppContext) {
        let (_daemon, window) = open_long_review(cx);
        let pointer = point_at_the_diff(cx, window);
        let line_top = top_of_line(cx, window, 10);
        let before = renders::of_file_tree();

        for _ in 0..3 {
            cx.update_window(window.into(), |_, window, cx| {
                window.dispatch_event(
                    ScrollEvent {
                        position: pointer,
                        delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
                        ..ScrollEvent::default()
                    }
                    .to_platform_input(),
                    cx,
                )
            })
            .unwrap();
            draw_as_the_app_draws(cx, window);
        }

        assert!(top_of_line(cx, window, 10) < line_top);
        assert_eq!(renders::of_file_tree(), before);
    }

    #[gpui_kit::test]
    fn any_change_to_the_queue_window_redraws_the_file_tree(cx: &mut TestAppContext) {
        let (_daemon, window) = open_long_review(cx);

        let renders = file_tree_renders_drawing_after(cx, window, |_, _, cx| cx.notify());

        assert_eq!(renders, 1);
    }

    #[gpui_kit::test]
    fn ticking_a_file_reviewed_redraws_the_file_tree_with_its_mark(cx: &mut TestAppContext) {
        let (_daemon, window) = open_long_review(cx);
        assert!(!file_tree_shows(cx, window, "file-reviewed-mark"));

        let renders = file_tree_renders_drawing_after(cx, window, |window, _, cx| {
            window.mark_file_reviewed(LONG_FILE.into(), true, cx)
        });

        assert!(renders > 0);
        assert!(file_tree_shows(cx, window, "file-reviewed-mark"));
    }

    #[gpui_kit::test]
    fn narrowing_the_tree_redraws_the_file_tree(cx: &mut TestAppContext) {
        let (_daemon, window) = open_long_review(cx);

        let renders = file_tree_renders_drawing_after(cx, window, |window, _, cx| {
            let source = window.shown_diff().unwrap().file_tree_source().clone();
            source.narrow_to(FileFilter::new("nothing-is-called-this"), cx);
        });

        assert!(renders > 0);
        assert!(file_tree_shows(cx, window, "no-matching-files"));
    }

    #[gpui_kit::test]
    fn typing_a_file_filter_redraws_the_file_tree(cx: &mut TestAppContext) {
        let (_daemon, window) = open_long_review(cx);

        let renders = file_tree_renders_drawing_after(cx, window, |window, gpui_window, cx| {
            let input = window
                .shown_diff()
                .unwrap()
                .file_filter()
                .unwrap()
                .input()
                .clone();
            input.update(cx, |input, cx| input.set_value("long", gpui_window, cx));
        });

        assert!(renders > 0);
    }

    #[gpui_kit::test]
    fn resizing_the_file_tree_redraws_it_at_the_new_width(cx: &mut TestAppContext) {
        let (_daemon, window) = open_long_review(cx);
        let width = NavigatorWidth::clamped(px(320.));

        let renders = file_tree_renders_drawing_after(cx, window, |window, _, cx| {
            window.resize_navigator(width, cx)
        });

        assert!(renders > 0);
        let shown = cx
            .update_window(window.into(), |_, window, _| {
                window.find("file-tree").bounds().size.width
            })
            .unwrap();
        assert_eq!(shown, width.pixels());
    }

    #[gpui_kit::test]
    fn switching_light_and_dark_redraws_the_file_tree(cx: &mut TestAppContext) {
        let (_daemon, window) = open_long_review(cx);

        let renders = file_tree_renders_drawing_after(cx, window, |_, _, cx| {
            Theme::change(ThemeMode::Dark, None, cx)
        });

        assert!(renders > 0);
    }

    fn hide_sidebar(cx: &mut TestAppContext, window: WindowHandle<QueueWindow>) {
        window
            .update(cx, |window, _, cx| window.toggle_sidebar(cx))
            .unwrap();
    }

    fn sidebar_hidden(cx: &mut TestAppContext, window: WindowHandle<QueueWindow>) -> bool {
        window
            .read_with(cx, |window, _| window.is_sidebar_hidden())
            .unwrap()
    }

    #[gpui_kit::test]
    fn the_next_session_opens_with_the_sidebar_shown_once_nothing_was_open(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let leaving = file(&daemon, "Leaving");
        let next = file(&daemon, "Next");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 2);
        keep_pending_only(&queue, &daemon, &[&leaving], cx);
        open_and_show(cx, window, &leaving);
        hide_sidebar(cx, window);

        keep_pending_only(&queue, &daemon, &[], cx);
        wait_for(cx, window, "nothing is open", |open| {
            matches!(open, OpenSession::Nothing)
        });
        open_and_show(cx, window, &next);

        assert!(!sidebar_hidden(cx, window));
    }

    fn open_in_a_fresh_window(cx: &mut TestAppContext) -> (WindowHandle<QueueWindow>, SessionId) {
        let daemon = TestDaemon::start();
        let id = file(&daemon, "Plan");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        open_and_show(cx, window, &id);
        (window, id)
    }

    fn sidebar_toggle_inset(cx: &mut TestAppContext, window: WindowHandle<QueueWindow>) -> Pixels {
        cx.update_window(window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.find("sidebar-toggle").bounds().left()
                - window.find(CONTENT_TITLE_BAR_ID).bounds().left()
        })
        .unwrap()
    }

    #[gpui_kit::test]
    fn the_session_header_is_the_title_bar_beside_the_sidebar_below_it(cx: &mut TestAppContext) {
        let (window, id) = open_in_a_fresh_window(cx);

        cx.update_window(window.into(), |_, window, cx| {
            window.render_frame(cx);
            let header_bar = window.find(CONTENT_TITLE_BAR_ID).bounds();
            let sidebar_bar = window.find(SIDEBAR_TITLE_BAR_ID).bounds();
            let row = session_row_id(&id);
            let first_row = window.find(row).bounds();
            assert_eq!(header_bar.top(), px(0.));
            assert_eq!(header_bar.size.height, TITLE_BAR_ROW_HEIGHT);
            assert_eq!(sidebar_bar.top(), px(0.));
            assert_eq!(sidebar_bar.size.height, TITLE_BAR_ROW_HEIGHT);
            assert!(first_row.top() >= TITLE_BAR_ROW_HEIGHT);
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn the_title_bar_gives_way_to_the_traffic_lights_once_the_sidebar_hides(
        cx: &mut TestAppContext,
    ) {
        let (window, _) = open_in_a_fresh_window(cx);
        assert!(sidebar_toggle_inset(cx, window) < TRAFFIC_LIGHTS_CLEARANCE);

        hide_sidebar(cx, window);
        assert!(sidebar_toggle_inset(cx, window) >= TRAFFIC_LIGHTS_CLEARANCE);

        cx.update_window(window.into(), |_, window, _| window.toggle_fullscreen())
            .unwrap();
        assert!(sidebar_toggle_inset(cx, window) < TRAFFIC_LIGHTS_CLEARANCE);
    }

    #[gpui_kit::test]
    fn a_press_on_a_title_bar_control_keeps_its_click(cx: &mut TestAppContext) {
        let (window, _) = open_in_a_fresh_window(cx);

        cx.update_window(window.into(), |_, window, cx| {
            window.render_frame(cx);
            let toggle = window.find("sidebar-toggle").bounds().center();
            window.drag(toggle, point(toggle.x + px(1.), toggle.y), cx);
        })
        .unwrap();

        assert!(sidebar_hidden(cx, window));
    }

    fn drag_from(cx: &mut TestAppContext, window: WindowHandle<QueueWindow>, id: &'static str) {
        cx.update_window(window.into(), |_, window, cx| {
            window.render_frame(cx);
            let from = window.find(id).bounds().center();
            window.drag(from, point(from.x + px(40.), from.y + px(40.)), cx);
        })
        .unwrap();
    }

    #[gpui_kit::test]
    #[should_panic(expected = "not implemented")]
    fn dragging_the_sidebar_title_bar_hands_the_move_to_the_platform(cx: &mut TestAppContext) {
        let (window, _) = open_in_a_fresh_window(cx);
        drag_from(cx, window, SIDEBAR_TITLE_BAR_ID);
    }

    #[gpui_kit::test]
    #[should_panic(expected = "not implemented")]
    fn dragging_the_session_identity_hands_the_move_to_the_platform(cx: &mut TestAppContext) {
        let (window, _) = open_in_a_fresh_window(cx);
        drag_from(cx, window, "session-title");
    }

    #[gpui_kit::test]
    fn the_sidebar_cannot_be_hidden_ahead_of_opening_a_session(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let id = file(&daemon, "Plan");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);

        hide_sidebar(cx, window);
        open_and_show(cx, window, &id);

        assert!(!sidebar_hidden(cx, window));
    }

    #[gpui_kit::test]
    fn the_sidebar_stays_hidden_as_the_next_pending_session_opens(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let staying = file(&daemon, "Staying");
        let leaving = file(&daemon, "Leaving");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 2);
        open_and_show(cx, window, &leaving);
        hide_sidebar(cx, window);

        keep_pending_only(&queue, &daemon, &[&staying], cx);
        wait_for(
            cx,
            window,
            "the staying session is shown",
            |open| matches!(open, OpenSession::Showing { id, .. } if *id == staying),
        );

        assert!(sidebar_hidden(cx, window));
    }

    #[gpui_kit::test]
    fn the_open_session_stays_open_while_others_stop_pending(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        file(&daemon, "Leaving");
        let staying = file(&daemon, "Staying");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 2);
        open_and_show(cx, window, &staying);

        keep_pending_only(&queue, &daemon, &[&staying], cx);
        cx.run_until_parked();

        let open = window
            .read_with(cx, |window, _| window.open_session.open_id().cloned())
            .unwrap();
        assert_eq!(open, Some(staying));
    }

    #[gpui_kit::test]
    fn a_session_that_was_never_pending_stays_open_as_the_queue_changes(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let never_pending = file(&daemon, "Never pending");
        let leaving = file(&daemon, "Leaving");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 2);
        keep_pending_only(&queue, &daemon, &[&leaving], cx);
        open_and_show(cx, window, &never_pending);

        keep_pending_only(&queue, &daemon, &[], cx);
        cx.run_until_parked();

        let open = window
            .read_with(cx, |window, _| window.open_session.open_id().cloned())
            .unwrap();
        assert_eq!(open, Some(never_pending));
    }

    #[gpui_kit::test]
    fn nothing_is_open_once_the_open_decided_session_is_announced_pruned(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let (window, queue, pruned) = open_a_decided_session(&daemon, cx);

        queue.update(cx, |queue, cx| {
            queue.record(Event::Pruned { id: pruned });
            cx.notify();
        });

        wait_for(cx, window, "nothing is open", |open| {
            matches!(open, OpenSession::Nothing)
        });
    }

    #[gpui_kit::test]
    fn nothing_is_open_once_the_open_decided_session_is_absent_on_subscribing_again(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let (window, queue, _) = open_a_decided_session(&daemon, cx);

        keep_pending_only(&queue, &daemon, &[], cx);

        wait_for(cx, window, "nothing is open", |open| {
            matches!(open, OpenSession::Nothing)
        });
    }

    fn open_a_decided_session(
        daemon: &TestDaemon,
        cx: &mut TestAppContext,
    ) -> (WindowHandle<QueueWindow>, Entity<SessionQueue>, SessionId) {
        let pruned = file(daemon, "Pruned");
        Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
            .unwrap()
            .decide(
                pruned.clone(),
                Ruling {
                    verdict: Verdict::Approved,
                    comment: None,
                    annotations: Vec::new(),
                },
            )
            .unwrap();
        let (window, queue) = queue_window_and_its_queue(daemon, cx);
        wait_until_decided(cx, &queue, &pruned);
        open_and_show(cx, window, &pruned);
        (window, queue, pruned)
    }

    fn file_review(daemon: &TestDaemon, title: &str) -> SessionId {
        Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
            .unwrap()
            .create(review_session(title, "/repo"))
            .unwrap()
    }

    fn shown_file_collapsed(window: &QueueWindow, path: &str, cx: &App) -> bool {
        window
            .shown_diff()
            .expect("a diff is shown")
            .state()
            .read(cx)
            .is_file_collapsed(path)
    }

    #[gpui_kit::test]
    fn a_late_fetch_for_another_session_leaves_the_shown_diff_as_it_is(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let ticked = file_review(&daemon, "Ticked");
        let shown = file_review(&daemon, "Shown");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 2);
        open_and_show(cx, window, &ticked);
        window
            .update(cx, |queue_window, window, cx| {
                let draft = DecisionDraft::new(window, cx);
                queue_window.decision_drafts.insert(ticked.clone(), draft);
                queue_window.mark_file_reviewed("a.txt".into(), true, cx);
                assert!(shown_file_collapsed(queue_window, "a.txt", cx));
            })
            .unwrap();
        open_and_show(cx, window, &shown);

        window
            .update(cx, |queue_window, _, cx| {
                let late = ParsedContent::parse(SessionContent::Review {
                    patch: PATCH_SNAPSHOT.to_owned(),
                    description: None,
                });
                let connected = queue_window.link.read(cx).times_connected();
                queue_window.settle_fetch(
                    &ticked,
                    Ok((late, ShownLines::AroundChanges)),
                    connected,
                    cx,
                );
                assert!(!shown_file_collapsed(queue_window, "a.txt", cx));
            })
            .unwrap();
    }

    #[gpui_kit::test]
    fn a_pending_session_reopens_with_its_ticked_files_collapsed(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let ticked = file_review(&daemon, "Ticked");
        let other = file_review(&daemon, "Other");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 2);
        open_and_show(cx, window, &ticked);
        window
            .update(cx, |queue_window, _, cx| {
                queue_window.mark_file_reviewed("a.txt".into(), true, cx);
            })
            .unwrap();
        open_and_show(cx, window, &other);

        open_and_show(cx, window, &ticked);

        window
            .update(cx, |queue_window, _, cx| {
                assert!(shown_file_collapsed(queue_window, "a.txt", cx));
            })
            .unwrap();
    }

    #[gpui_kit::test]
    fn a_decided_session_opens_with_no_file_collapsed_by_its_leftover_draft(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let id = file_review(&daemon, "Decided");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
            .unwrap()
            .decide(
                id.clone(),
                Ruling {
                    verdict: Verdict::Approved,
                    comment: None,
                    annotations: Vec::new(),
                },
            )
            .unwrap();
        wait_until_decided(cx, &queue, &id);

        window
            .update(cx, |queue_window, window, cx| {
                let mut draft = DecisionDraft::new(window, cx);
                assert!(draft.mark_file_reviewed("a.txt".into(), true));
                queue_window.decision_drafts.insert(id.clone(), draft);
            })
            .unwrap();
        open_and_show(cx, window, &id);

        window
            .update(cx, |queue_window, _, cx| {
                assert!(queue_window.decision_drafts.contains_key(&id));
                assert!(
                    queue_window
                        .open_decision(cx)
                        .as_ref()
                        .and_then(OpenDecision::reviewed_files)
                        .is_none()
                );
                assert!(!shown_file_collapsed(queue_window, "a.txt", cx));
            })
            .unwrap();
    }

    #[gpui_kit::test]
    fn a_diff_returns_to_its_first_file_header_once_its_open_session_is_decided(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let added_lines: String = (1..=80).map(|line| format!("+line {line}\n")).collect();
        let long_patch = format!(
            "diff --git a/src/long.rs b/src/long.rs\nnew file mode 100644\n--- /dev/null\n+++ b/src/long.rs\n@@ -0,0 +1,80 @@\n{added_lines}"
        );
        let mut client =
            Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
                .unwrap();
        let id = client.create(review_session("Long", "/repo")).unwrap();
        client
            .decide(
                id.clone(),
                Ruling {
                    verdict: Verdict::Approved,
                    comment: None,
                    annotations: Vec::new(),
                },
            )
            .unwrap();
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_decided(cx, &queue, &id);

        window
            .update(cx, |queue_window, _, cx| {
                queue_window.open_session = OpenSession::Loading { id: id.clone() };
                let fetched_while_pending = ParsedContent::parse(SessionContent::Review {
                    patch: long_patch,
                    description: None,
                });
                let connected = queue_window.link.read(cx).times_connected();
                queue_window.settle_fetch(
                    &id,
                    Ok((fetched_while_pending, ShownLines::AroundChanges)),
                    connected,
                    cx,
                );
            })
            .unwrap();
        for _ in 0..2 {
            cx.update_window(window.into(), |_, window, cx| window.render_frame(cx))
                .unwrap();
        }

        cx.update_window(window.into(), |_, window, _| {
            let diff_top = window.find("diff-body").bounds().top();
            let headers = window.find_all_by_label("Collapse src/long.rs");
            let [header] = headers.as_slice() else {
                panic!(
                    "expected one header for src/long.rs, found {}",
                    headers.len()
                );
            };
            assert!(
                header.path().contains(&diff_file_id(0)),
                "the file header is pinned over the diff, so deciding scrolled into the file"
            );
            assert!(header.bounds().top() >= diff_top);
        })
        .unwrap();
    }

    fn match_count_of_the_shown_content(window: &QueueWindow) -> Option<MatchCount> {
        window.shown_findable()?.match_count()
    }

    #[gpui_kit::test]
    fn closing_find_forgets_what_it_found_in_the_shown_content(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let id = file_review(&daemon, "Found");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        open_and_show(cx, window, &id);

        window
            .update(cx, |queue_window, window, cx| {
                queue_window.open_find(window, cx);
                queue_window
                    .shown_findable_mut()
                    .expect("a diff is shown")
                    .find(&FindQuery::new("new", MatchCase::Ignore), cx);
                assert!(match_count_of_the_shown_content(queue_window).is_some());

                queue_window.dismiss_find(window, cx);

                assert_eq!(match_count_of_the_shown_content(queue_window), None);
            })
            .unwrap();
    }

    #[gpui_kit::test]
    fn a_theme_change_recolors_what_find_found(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let id = file_review(&daemon, "Found");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        open_and_show(cx, window, &id);
        cx.update(|cx| Theme::change(ThemeMode::Light, None, cx));
        let found_in_light = window
            .update(cx, |queue_window, window, cx| {
                queue_window.open_find(window, cx);
                queue_window
                    .shown_findable_mut()
                    .expect("a diff is shown")
                    .find(&FindQuery::new("new", MatchCase::Ignore), cx);
                queue_window
                    .shown_diff()
                    .expect("a diff is shown")
                    .match_backgrounds()
            })
            .unwrap();
        assert!(!found_in_light.is_empty());

        cx.update(|cx| Theme::change(ThemeMode::Dark, None, cx));
        cx.run_until_parked();

        let found_in_dark = window
            .read_with(cx, |queue_window, _| {
                queue_window
                    .shown_diff()
                    .expect("a diff is shown")
                    .match_backgrounds()
            })
            .unwrap();
        assert_ne!(found_in_dark, found_in_light);
    }

    #[gpui_kit::test]
    fn a_doc_text_changed_while_find_is_open_is_searched_again(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let id = file_doc_with(&daemon, "# Queue\n\nalpha\n");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        open_and_show(cx, window, &id);
        window
            .update(cx, |queue_window, window, cx| {
                queue_window.open_find(window, cx)
            })
            .unwrap();
        cx.update_window(window.into(), |_, window, cx| window.input("gamma", cx))
            .unwrap();
        let paragraph = window
            .read_with(cx, |queue_window, _| {
                assert_eq!(match_count_of_the_shown_content(queue_window), None);
                let doc = queue_window.shown_doc().expect("a doc is shown");
                let (last, _) = doc.annotated().doc.leaf_refs().last().expect("a paragraph");
                match doc.content_at(last) {
                    Some(ContentRef::Text(text)) => text.clone(),
                    _ => panic!("the paragraph is text"),
                }
            })
            .unwrap();

        paragraph.update(cx, |text, cx| text.set_text("gamma", cx));
        cx.run_until_parked();

        let count = window
            .read_with(cx, |queue_window, _| {
                match_count_of_the_shown_content(queue_window)
            })
            .unwrap();
        assert_eq!(
            count,
            Some(MatchCount {
                current: 0,
                total: 1
            })
        );
    }

    #[gpui_kit::test]
    fn the_find_bar_sits_between_a_review_description_and_its_diff(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let id =
            Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
                .unwrap()
                .create(NewSession {
                    description: Some("Start with `queue.rs`.\n".parse().unwrap()),
                    ..review_session("Described", "/repo")
                })
                .unwrap();
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        open_and_show(cx, window, &id);
        window
            .update(cx, |queue_window, window, cx| {
                queue_window.open_find(window, cx)
            })
            .unwrap();
        cx.update_window(window.into(), |_, window, cx| window.render_frame(cx))
            .unwrap();

        cx.update_window(window.into(), |_, window, _| {
            let description = window.find("review-description").bounds();
            let find_bar = window.find("find-bar").bounds();
            let diff = window.find("diff-body").bounds();
            assert!(find_bar.top() >= description.bottom());
            assert!(diff.top() >= find_bar.bottom());
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn the_find_bar_sits_between_the_header_and_a_doc(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let id = file(&daemon, "Doc");
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 1);
        open_and_show(cx, window, &id);
        window
            .update(cx, |queue_window, window, cx| {
                queue_window.open_find(window, cx)
            })
            .unwrap();
        cx.update_window(window.into(), |_, window, cx| window.render_frame(cx))
            .unwrap();

        cx.update_window(window.into(), |_, window, _| {
            let header = window.find(CONTENT_TITLE_BAR_ID).bounds();
            let find_bar = window.find("find-bar").bounds();
            let content = window.find("content").bounds();
            assert!(find_bar.top() >= header.bottom());
            assert!(content.top() >= find_bar.bottom());
        })
        .unwrap();
    }

    fn file_doc_with_an_image(daemon: &TestDaemon) -> SessionId {
        file_doc_with(daemon, "# Queue\n\n![the queue](queue.png)\n")
    }

    fn file_doc_with(daemon: &TestDaemon, snapshot: &str) -> SessionId {
        let mut client =
            Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
                .unwrap();
        let id = client
            .create(NewSession {
                filing: annotate_filing("Queue redesign", "/repos/alpha"),
                snapshot: snapshot.to_owned(),
                description: None,
                attachments: vec![AttachmentDeclaration {
                    name: "queue.png".to_owned(),
                    kind: AttachmentKind::Image,
                }],
            })
            .unwrap();
        client
            .attach(
                id.clone(),
                "queue.png".to_owned(),
                AttachmentData::new(include_bytes!("../../tests/fixtures/queue-mock.png").to_vec()),
            )
            .unwrap();
        client.commit(id.clone()).unwrap();
        id
    }

    fn rendered<T>(
        cx: &mut TestAppContext,
        window: WindowHandle<QueueWindow>,
        look: impl FnOnce(&mut Window) -> T,
    ) -> T {
        cx.run_until_parked();
        cx.update_window(window.into(), |_, window, cx| {
            window.render_frame(cx);
            look(window)
        })
        .unwrap()
    }

    fn lightbox_open_on_an_image(
        daemon: &TestDaemon,
        cx: &mut TestAppContext,
    ) -> (WindowHandle<QueueWindow>, SessionId) {
        lightbox_open_on_the_first_image_of(file_doc_with_an_image(daemon), daemon, cx)
    }

    fn lightbox_open_on_the_first_image_of(
        id: SessionId,
        daemon: &TestDaemon,
        cx: &mut TestAppContext,
    ) -> (WindowHandle<QueueWindow>, SessionId) {
        let (window, queue) = queue_window_and_its_queue(daemon, cx);
        wait_until_listed(cx, &queue, 1);
        open_and_show(cx, window, &id);
        wait_until_the_image_is_shown(cx, window);
        click_the_first_image(cx, window);
        (window, id)
    }

    fn wait_until_the_image_is_shown(cx: &mut TestAppContext, window: WindowHandle<QueueWindow>) {
        wait_until(cx, window.into(), "the image is shown", |window, _| {
            !window.find_all("image-shown").is_empty()
                && window.find_all("image-loading").is_empty()
                && window.find_all("image-decoding").is_empty()
        });
    }

    fn click_the_first_image(cx: &mut TestAppContext, window: WindowHandle<QueueWindow>) {
        cx.update_window(window.into(), |_, window, cx| {
            window
                .within(("block", 1usize))
                .click(("drawn-image", 0usize), cx)
        })
        .unwrap();
    }

    fn press(cx: &mut TestAppContext, window: WindowHandle<QueueWindow>, key: &str) {
        cx.update_window(window.into(), |_, window, cx| window.press(key, cx))
            .unwrap();
    }

    fn open_surfaces(cx: &mut TestAppContext, window: WindowHandle<QueueWindow>) -> (bool, bool) {
        window
            .read_with(cx, |queue_window, _| {
                (
                    queue_window
                        .shown_doc()
                        .is_some_and(|doc| doc.lightboxed().is_some()),
                    queue_window.find_bar.as_ref().is_some_and(FindBar::is_open),
                )
            })
            .unwrap()
    }

    fn an_image_shown_with_keys_bound(
        daemon: &TestDaemon,
        cx: &mut TestAppContext,
    ) -> WindowHandle<QueueWindow> {
        let id = file_doc_with_an_image(daemon);
        let (window, queue) = queue_window_and_its_queue(daemon, cx);
        cx.update(crate::ui::bind_keys);
        wait_until_listed(cx, &queue, 1);
        open_and_show(cx, window, &id);
        wait_until_the_image_is_shown(cx, window);
        window
    }

    fn shown_with_keys_bound(
        daemon: &TestDaemon,
        cx: &mut TestAppContext,
    ) -> WindowHandle<QueueWindow> {
        let window = an_image_shown_with_keys_bound(daemon, cx);
        window
            .update(cx, |queue_window, window, cx| {
                queue_window.open_find(window, cx)
            })
            .unwrap();
        window
    }

    #[gpui_kit::test]
    fn escape_in_the_find_query_closes_the_find_bar(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let window = shown_with_keys_bound(&daemon, cx);
        assert_eq!(open_surfaces(cx, window), (false, true));

        press(cx, window, "escape");

        assert_eq!(open_surfaces(cx, window), (false, false));
    }

    #[gpui_kit::test]
    fn escape_once_focus_has_left_the_find_query_closes_the_find_bar(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let window = shown_with_keys_bound(&daemon, cx);
        window
            .update(cx, |queue_window, window, cx| {
                queue_window.focus_window(window, cx)
            })
            .unwrap();

        press(cx, window, "escape");

        assert_eq!(open_surfaces(cx, window), (false, false));
    }

    #[gpui_kit::test]
    fn escape_in_a_lightbox_opened_over_the_find_bar_closes_only_the_lightbox(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let window = shown_with_keys_bound(&daemon, cx);
        click_the_first_image(cx, window);
        assert_eq!(open_surfaces(cx, window), (true, true));

        press(cx, window, "escape");

        assert_eq!(open_surfaces(cx, window), (false, true));
    }

    fn overall_comment_is_focused(
        cx: &mut TestAppContext,
        window: WindowHandle<QueueWindow>,
    ) -> bool {
        window
            .update(cx, |queue_window, window, cx| {
                let id = queue_window.decidable_session(cx).unwrap();
                queue_window.decision_drafts[&id]
                    .overall_comment()
                    .focus_handle(cx)
                    .is_focused(window)
            })
            .unwrap()
    }

    #[gpui_kit::test]
    fn a_lightbox_opened_from_a_comment_being_written_hands_focus_back_to_it(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let window = an_image_shown_with_keys_bound(&daemon, cx);
        window
            .update(cx, |queue_window, window, cx| {
                queue_window.toggle_overall_comment(window, cx)
            })
            .unwrap();
        assert!(overall_comment_is_focused(cx, window));
        click_the_first_image(cx, window);
        assert!(!overall_comment_is_focused(cx, window));

        press(cx, window, "escape");

        assert_eq!(open_surfaces(cx, window), (false, false));
        assert!(overall_comment_is_focused(cx, window));
    }

    #[gpui_kit::test]
    fn escape_once_a_lightbox_over_the_find_bar_has_closed_closes_the_find_bar(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let window = shown_with_keys_bound(&daemon, cx);
        click_the_first_image(cx, window);
        press(cx, window, "escape");
        assert_eq!(open_surfaces(cx, window), (false, true));

        press(cx, window, "escape");

        assert_eq!(open_surfaces(cx, window), (false, false));
    }

    fn begin_sending(cx: &mut TestAppContext, window: WindowHandle<QueueWindow>, id: &SessionId) {
        window
            .update(cx, |queue_window, _, cx| {
                queue_window
                    .decision_drafts
                    .get_mut(id)
                    .unwrap()
                    .begin_sending(cx)
                    .unwrap();
            })
            .unwrap();
    }

    #[gpui_kit::test]
    fn a_region_being_drawn_as_its_draft_starts_sending_is_hidden_and_records_nothing(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let (window, id) = lightbox_open_on_an_image(&daemon, cx);
        let image = rendered(cx, window, |window| window.find("lightbox-zoomed").bounds());
        window
            .update(cx, |queue_window, window, cx| {
                queue_window.press_in_lightbox(image.center(), Modifiers::default(), window, cx);
                queue_window.drag_in_lightbox(image.bottom_right(), cx);
            })
            .unwrap();
        assert!(rendered(cx, window, |window| {
            window.try_find("region-being-drawn").is_some()
        }));

        begin_sending(cx, window, &id);

        assert!(rendered(cx, window, |window| {
            window.try_find("region-being-drawn").is_none()
        }));
        window
            .update(cx, |queue_window, window, cx| {
                queue_window.drag_in_lightbox(image.origin, cx);
                queue_window.release_in_lightbox(window, cx);
            })
            .unwrap();
        window
            .update(cx, |queue_window, _, _| {
                assert!(queue_window.decision_drafts[&id].annotations().is_empty());
            })
            .unwrap();
    }

    #[gpui_kit::test]
    fn a_region_being_drawn_as_the_lightbox_steps_to_another_image_is_dropped(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let id = file_doc_with(
            &daemon,
            "# Queue\n\n![first](queue.png)\n\n![second](queue.png)\n",
        );
        let (window, id) = lightbox_open_on_the_first_image_of(id, &daemon, cx);
        let image = rendered(cx, window, |window| window.find("lightbox-zoomed").bounds());
        window
            .update(cx, |queue_window, window, cx| {
                queue_window.press_in_lightbox(image.center(), Modifiers::default(), window, cx);
                queue_window.drag_in_lightbox(image.bottom_right(), cx);
                queue_window.step_lightbox(StepDirection::Next, cx);
            })
            .unwrap();

        assert!(rendered(cx, window, |window| {
            window.find("lightbox").label() == Some("second")
                && window.try_find("region-being-drawn").is_none()
        }));
        window
            .update(cx, |queue_window, window, cx| {
                queue_window.drag_in_lightbox(image.origin, cx);
                queue_window.release_in_lightbox(window, cx);
            })
            .unwrap();
        window
            .update(cx, |queue_window, _, _| {
                assert!(queue_window.decision_drafts[&id].annotations().is_empty());
            })
            .unwrap();
    }

    #[gpui_kit::test]
    fn a_lightbox_left_open_as_its_draft_stops_being_editable_takes_away_the_region_tool(
        cx: &mut TestAppContext,
    ) {
        let daemon = TestDaemon::start();
        let (window, id) = lightbox_open_on_an_image(&daemon, cx);
        assert!(rendered(cx, window, |window| {
            window
                .within("lightbox")
                .try_find("lightbox-region")
                .is_some()
        }));

        begin_sending(cx, window, &id);
        let image = rendered(cx, window, |window| {
            assert!(window.try_find("lightbox-stage").is_some());
            assert!(
                window
                    .within("lightbox")
                    .try_find("lightbox-region")
                    .is_none()
            );
            window.find("lightbox-zoomed").bounds()
        });
        window
            .update(cx, |queue_window, _, cx| {
                queue_window.choose_lightbox_tool(LightboxTool::Region, cx)
            })
            .unwrap();
        cx.update_window(window.into(), |_, window, cx| {
            window.drag(image.center(), image.bottom_right(), cx);
        })
        .unwrap();

        assert!(rendered(cx, window, |window| {
            window.try_find("region-being-drawn").is_none()
        }));
    }

    #[gpui_kit::test]
    fn a_draft_being_sent_refuses_to_mark_a_file_reviewed(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let window = queue_window(&daemon, cx);
        window
            .update(cx, |_, window, cx| {
                let mut draft = DecisionDraft::new(window, cx);
                draft.begin_sending(cx).unwrap();
                assert!(!draft.mark_file_reviewed("a.txt".into(), true));
                assert!(!draft.reviewed_files().contains("a.txt"));
            })
            .unwrap();
    }

    #[gpui_kit::test]
    fn a_reviews_diff_is_released_once_another_session_is_shown(cx: &mut TestAppContext) {
        let daemon = TestDaemon::start();
        let first = file_session(&daemon, review_session("First", "/repo"));
        let second = file_session(&daemon, review_session("Second", "/repo"));
        let (window, queue) = queue_window_and_its_queue(&daemon, cx);
        wait_until_listed(cx, &queue, 2);
        open_and_show(cx, window, &first);
        wait_until(cx, window.into(), "the file tree is drawn", |window, _| {
            !window.find_all_by_role(Role::TreeItem).is_empty()
        });
        let diff = window
            .read_with(cx, |window, _| {
                window.shown_diff().unwrap().state().downgrade()
            })
            .unwrap();

        open_and_show(cx, window, &second);

        wait_until(cx, window.into(), "the first diff is released", |_, _| {
            diff.upgrade().is_none()
        });
    }
}
