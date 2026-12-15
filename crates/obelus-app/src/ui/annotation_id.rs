use std::sync::Arc;

use gpui_kit::ElementId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnotationId {
    Drafted(usize),
    Recorded(usize),
}

impl AnnotationId {
    pub fn listed(self) -> ElementId {
        self.child("listed")
    }

    pub fn child(self, name: &'static str) -> ElementId {
        ElementId::NamedChild(Arc::new(self.into()), name.into())
    }
}

impl From<AnnotationId> for ElementId {
    fn from(id: AnnotationId) -> Self {
        match id {
            AnnotationId::Drafted(issued) => ElementId::from(("annotation", issued)),
            AnnotationId::Recorded(index) => ElementId::from(("recorded-annotation", index)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_annotation_keeps_the_element_id_the_views_have_always_drawn_it_under() {
        assert_eq!(
            ElementId::from(AnnotationId::Drafted(3)),
            ElementId::from(("annotation", 3usize))
        );
        assert_eq!(
            ElementId::from(AnnotationId::Recorded(3)),
            ElementId::from(("recorded-annotation", 3usize))
        );
    }

    #[test]
    fn a_drafted_and_a_recorded_annotation_never_share_an_element_id() {
        assert_ne!(
            ElementId::from(AnnotationId::Drafted(0)),
            ElementId::from(AnnotationId::Recorded(0))
        );
    }

    #[test]
    fn annotations_of_one_kind_keep_their_element_ids_apart() {
        assert_ne!(
            ElementId::from(AnnotationId::Drafted(0)),
            ElementId::from(AnnotationId::Drafted(1))
        );
        assert_ne!(
            ElementId::from(AnnotationId::Recorded(0)),
            ElementId::from(AnnotationId::Recorded(1))
        );
    }
}
