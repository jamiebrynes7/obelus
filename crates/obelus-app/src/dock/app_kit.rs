use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;
use objc2_foundation::NSString;

use crate::dock::DockBadge;

pub struct AppKitDock {
    main_thread: MainThreadMarker,
}

impl AppKitDock {
    pub fn on_main_thread() -> Option<Self> {
        MainThreadMarker::new().map(|main_thread| Self { main_thread })
    }
}

impl DockBadge for AppKitDock {
    fn set_badge_label(&mut self, label: Option<&str>) {
        let label = label.map(NSString::from_str);
        NSApplication::sharedApplication(self.main_thread)
            .dockTile()
            .setBadgeLabel(label.as_deref());
    }
}
