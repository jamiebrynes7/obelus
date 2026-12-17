use std::{cell::RefCell, rc::Rc};

use gpui_kit::{AppContext, ParentElement as _, TestAppContext, div};

use super::{Diff, DiffAnnotation, DiffLinePosition, DiffSide, DiffState, document::fixture};

#[gpui_kit::test]
fn test_diff_builder(cx: &mut TestAppContext) {
    cx.update(crate::test_app::init);
    let document = fixture::document(
        Some(("before.rs", "let value = 1;\n")),
        Some(("after.rs", "let value = 2;\n")),
    );
    let state = cx.new(|cx| DiffState::new([document.clone()], cx));
    let defaults = Diff::new(&state);
    assert_eq!(defaults.state.entity_id(), state.entity_id());
    assert!(defaults.annotations.items.is_empty());
    assert!(defaults.header_suffix.is_none());
    assert!(defaults.annotation_content.is_none());

    let suffix_calls = Rc::new(RefCell::new(Vec::new()));
    let position = DiffLinePosition::new("after.rs", DiffSide::Modified, 1);
    let annotation = DiffAnnotation::line("review-comment", position.clone());
    let annotation_calls = Rc::new(RefCell::new(Vec::new()));
    let diff = Diff::new(&state)
        .annotations([annotation.clone()])
        .render_header_suffix({
            let suffix_calls = suffix_calls.clone();
            move |document, _, _| {
                suffix_calls.borrow_mut().push((
                    document.original_path().cloned(),
                    document.modified_path().cloned(),
                ));
                div().child("suffix")
            }
        })
        .render_annotation({
            let annotation_calls = annotation_calls.clone();
            move |annotation, _, _| {
                assert_eq!(annotation.id(), &"review-comment".into());
                annotation_calls
                    .borrow_mut()
                    .push(annotation.position().cloned().unwrap());
                div().child("Review comment")
            }
        });

    assert_eq!(diff.state.entity_id(), state.entity_id());
    assert_eq!(diff.annotations.items.len(), 1);
    assert_eq!(diff.annotations.items[0].id(), annotation.id());
    assert_eq!(diff.annotations.items[0].position(), Some(&position));
    assert_eq!(diff.annotations.lines[&position], [0]);

    let window = cx.add_empty_window();
    window.update(|window, cx| {
        let render = diff.header_suffix.as_ref().unwrap();
        let _ = render(&document, window, cx);
        let render = diff.annotation_content.as_ref().unwrap();
        let _ = render(&diff.annotations.items[0], window, cx);
    });
    assert_eq!(
        suffix_calls.borrow().as_slice(),
        &[(Some("before.rs".into()), Some("after.rs".into()))]
    );
    assert_eq!(annotation_calls.borrow().as_slice(), &[position]);
}

#[cfg(feature = "test-support")]
mod clicks {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
    use gpui_kit::{
        AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
        Point, Render, StatefulInteractiveElement as _, Styled as _, TestAppContext,
        TestSupportExt as _, VisualTestContext, Window, div, point, px,
    };

    use crate::{Diff, DiffEvent, DiffState, document::fixture};

    struct Host {
        state: Entity<DiffState>,
        suffix_clicks: Rc<Cell<usize>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let suffix_clicks = self.suffix_clicks.clone();
            div().w(px(600.)).h(px(400.)).child(
                Diff::new(&self.state)
                    .size_full()
                    .render_header_suffix(move |_, _, _| {
                        let suffix_clicks = suffix_clicks.clone();
                        div()
                            .id("suffix-control")
                            .test_support()
                            .size_4()
                            .on_click(move |_, _, _| suffix_clicks.set(suffix_clicks.get() + 1))
                    }),
            )
        }
    }

    fn draw(cx: &mut VisualTestContext) {
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update(|window, cx| {
                _ = window.draw(cx);
            });
        }
    }

    fn collapsed(state: &Entity<DiffState>, cx: &mut VisualTestContext) -> bool {
        cx.update(|_, cx| state.read(cx).is_file_collapsed("code.rs"))
    }

    fn click(at: Point<gpui_kit::Pixels>, cx: &mut VisualTestContext) {
        cx.simulate_click(at, Default::default());
        draw(cx);
    }

    #[gpui_kit::test]
    fn clicking_anywhere_on_a_file_header_toggles_it_but_its_suffix_does_not(
        cx: &mut TestAppContext,
    ) {
        cx.update(crate::test_app::init);
        let state = cx.new(|cx| {
            DiffState::new(
                [fixture::modified("code.rs", "one\ntwo\n", "one\nTWO\n")],
                cx,
            )
        });
        let events = Rc::new(RefCell::new(Vec::new()));
        let _records_events = cx.update(|cx| {
            let events = events.clone();
            cx.subscribe(&state, move |_, event: &DiffEvent, _| match event {
                DiffEvent::FileCollapsed(path) => {
                    events.borrow_mut().push(format!("collapsed {path}"))
                }
                DiffEvent::FileExpanded(path) => {
                    events.borrow_mut().push(format!("expanded {path}"))
                }
                _ => {}
            })
        });
        let suffix_clicks = Rc::new(Cell::new(0));
        let (_, cx) = cx.add_window_view({
            let (state, suffix_clicks) = (state.clone(), suffix_clicks.clone());
            move |_, _| Host {
                state,
                suffix_clicks,
            }
        });
        draw(cx);
        let row = cx.update(|window, _| window.find("file-header-toggle").bounds());
        let path = point(row.left() + row.size.width * 0.3, row.center().y);

        click(path, cx);
        assert!(
            collapsed(&state, cx),
            "a click on the path collapses the file"
        );
        click(path, cx);
        assert!(!collapsed(&state, cx), "a second click expands it");

        let chevron = cx.update(|window, _| window.find_by_label("Collapse code.rs").bounds());
        click(chevron.center(), cx);
        assert!(
            collapsed(&state, cx),
            "a click on the chevron toggles the file once"
        );

        let suffix = cx.update(|window, _| window.find("suffix-control").bounds());
        click(suffix.center(), cx);
        assert_eq!(suffix_clicks.get(), 1, "the suffix control gets its click");
        assert!(
            collapsed(&state, cx),
            "a click on the suffix leaves the file as it was"
        );
        assert_eq!(
            *events.borrow(),
            ["collapsed code.rs", "expanded code.rs", "collapsed code.rs"],
            "each toggle is announced once, and the suffix click announces nothing"
        );
    }
}
