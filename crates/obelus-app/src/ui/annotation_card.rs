use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Enter, Textarea, TextareaState};
use gpui_kit::component::{ActiveTheme, Disableable, Icon, Sizable};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Entity, IntoElement, KeyBinding, ParentElement,
    SharedString, Styled, TestSupportExt, Window, actions, div, prelude::*,
};

use crate::ui::QueueWindow;
use crate::ui::annotation::AnnotationDraft;
use crate::ui::annotation_id::AnnotationId;
use crate::ui::finished_annotation::{Frame, LOCATION_ID, finished_annotation};

actions!(annotation_card, [LeaveAnnotationComment]);

const COMMENT_LABEL: &str = "Comment";
const COMMENT_BOX_CONTEXT: &str = "AnnotationComment";
const UNSAVED_CARD_CONTEXT: &str = "UnsavedAnnotationCard";

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(
            "ctrl-enter",
            Enter {
                secondary: true,
                shift: false,
            },
            Some(&format!("{COMMENT_BOX_CONTEXT} > Input")),
        ),
        KeyBinding::new("escape", LeaveAnnotationComment, Some(UNSAVED_CARD_CONTEXT)),
    ]);
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type EnterHandler = Rc<dyn Fn(&Enter, &mut Window, &mut App)>;
type LeaveHandler = Rc<dyn Fn(&LeaveAnnotationComment, &mut Window, &mut App)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardAccess {
    Editable,
    ReadOnly,
}

pub struct AnnotationCard {
    location: Option<SharedString>,
    comment: Entity<TextareaState>,
    is_saved: bool,
    can_save: bool,
    save: ClickHandler,
    save_on_secondary_enter: EnterHandler,
    edit: ClickHandler,
    cancel: ClickHandler,
    leave: LeaveHandler,
    remove: ClickHandler,
}

impl AnnotationCard {
    pub fn of(
        annotation: &AnnotationDraft,
        location: Option<SharedString>,
        cx: &Context<QueueWindow>,
    ) -> Self {
        Self {
            location,
            comment: annotation.comment.clone(),
            is_saved: annotation.is_saved(),
            can_save: annotation.can_save(cx),
            save: annotation_listener(annotation.id, QueueWindow::save_annotation, cx),
            save_on_secondary_enter: {
                let id = annotation.id;
                Rc::new(cx.listener(move |queue_window, enter: &Enter, window, cx| {
                    if enter.secondary {
                        queue_window.save_annotation(&id, window, cx)
                    } else {
                        cx.propagate()
                    }
                }))
            },
            edit: annotation_listener(annotation.id, QueueWindow::edit_annotation, cx),
            cancel: annotation_listener(annotation.id, QueueWindow::cancel_annotation, cx),
            leave: {
                let id = annotation.id;
                Rc::new(cx.listener(
                    move |queue_window, _: &LeaveAnnotationComment, window, cx| {
                        queue_window.leave_annotation_comment(&id, window, cx)
                    },
                ))
            },
            remove: annotation_listener(
                annotation.id,
                |queue_window, id, _, cx| queue_window.remove_annotation(id, cx),
                cx,
            ),
        }
    }

    pub fn render(&self, access: CardAccess, frame: Frame, cx: &App) -> AnyElement {
        if self.is_saved {
            self.saved(access, frame, cx)
        } else {
            self.unsaved(access, cx)
        }
    }

    fn unsaved(&self, access: CardAccess, cx: &App) -> AnyElement {
        let theme = cx.theme();
        let (save, cancel) = (self.save.clone(), self.cancel.clone());
        let save_on_secondary_enter = self.save_on_secondary_enter.clone();
        let leave = self.leave.clone();
        div()
            .key_context(UNSAVED_CARD_CONTEXT)
            .on_action(move |action: &LeaveAnnotationComment, window, cx| leave(action, window, cx))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .children(self.location.clone().map(|location| {
                        div()
                            .id(LOCATION_ID)
                            .test_support()
                            .aria_label(location.clone())
                            .min_w_0()
                            .truncate()
                            .text_color(theme.muted_foreground)
                            .child(location)
                    }))
                    .child(
                        div()
                            .id("unsaved-comment")
                            .test_support()
                            .aria_label("Unsaved")
                            .px_1()
                            .rounded_sm()
                            .bg(theme.warning.opacity(0.25))
                            .text_color(theme.foreground)
                            .child("Unsaved"),
                    ),
            )
            .child(
                div()
                    .id("annotation-comment")
                    .test_support()
                    .key_context(COMMENT_BOX_CONTEXT)
                    .on_action(move |enter: &Enter, window, cx| {
                        save_on_secondary_enter(enter, window, cx)
                    })
                    .child(
                        Textarea::new(&self.comment)
                            .aria_label(self.location.clone().unwrap_or(COMMENT_LABEL.into()))
                            .disabled(access == CardAccess::ReadOnly),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new("cancel-annotation")
                            .label("Cancel")
                            .ghost()
                            .small()
                            .disabled(access == CardAccess::ReadOnly)
                            .on_click(move |event, window, cx| cancel(event, window, cx)),
                    )
                    .child(
                        Button::new("save-annotation")
                            .label("Save")
                            .primary()
                            .small()
                            .disabled(access == CardAccess::ReadOnly || !self.can_save)
                            .on_click(move |event, window, cx| save(event, window, cx)),
                    ),
            )
            .into_any_element()
    }

    fn saved(&self, access: CardAccess, frame: Frame, cx: &App) -> AnyElement {
        let (edit, remove) = (self.edit.clone(), self.remove.clone());
        let actions = div()
            .flex()
            .flex_none()
            .gap_1()
            .child(card_action(
                "edit-annotation",
                IconName::Pencil,
                "Edit",
                access,
                edit,
            ))
            .child(card_action(
                "remove-annotation",
                IconName::Trash,
                "Remove",
                access,
                remove,
            ));
        finished_annotation(
            "saved-comment",
            self.location.clone(),
            self.comment.read(cx).value().as_ref(),
            Some(actions.into_any_element()),
            frame,
            cx,
        )
    }
}

fn card_action(
    id: &'static str,
    icon: IconName,
    action: &'static str,
    access: CardAccess,
    act: ClickHandler,
) -> Button {
    Button::new(id)
        .icon(Icon::new(icon))
        .tooltip(action)
        .accessibility_label(action)
        .ghost()
        .xsmall()
        .disabled(access == CardAccess::ReadOnly)
        .on_click(move |event, window, cx| act(event, window, cx))
}

fn annotation_listener(
    id: AnnotationId,
    act: fn(&mut QueueWindow, &AnnotationId, &mut Window, &mut Context<QueueWindow>),
    cx: &Context<QueueWindow>,
) -> ClickHandler {
    Rc::new(
        cx.listener(move |queue_window, _: &ClickEvent, window, cx| {
            act(queue_window, &id, window, cx)
        }),
    )
}
