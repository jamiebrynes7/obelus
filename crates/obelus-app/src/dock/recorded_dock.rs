use std::cell::RefCell;
use std::rc::Rc;

use crate::dock::DockBadge;

#[derive(Clone, Default)]
pub struct RecordedDock {
    labels: Rc<RefCell<Vec<Option<String>>>>,
}

impl RecordedDock {
    pub fn shown(&self) -> Vec<Option<String>> {
        self.labels.borrow().clone()
    }
}

impl DockBadge for RecordedDock {
    fn set_badge_label(&mut self, label: Option<&str>) {
        self.labels.borrow_mut().push(label.map(str::to_owned));
    }
}

pub fn badges(labels: &[Option<&str>]) -> Vec<Option<String>> {
    labels
        .iter()
        .map(|label| label.map(str::to_owned))
        .collect()
}
