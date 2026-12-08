use obelus_protocol::SessionUrl;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};

pub trait SessionOpener: Send + Sync {
    fn open(&self, url: &SessionUrl);
}

pub struct WorkspaceSessionOpener;

impl SessionOpener for WorkspaceSessionOpener {
    fn open(&self, url: &SessionUrl) {
        let session = url.session();
        let Some(ns_url) = NSURL::URLWithString(&NSString::from_str(&url.to_string())) else {
            tracing::error!(%session, %url, "cannot open a session url that NSURL refuses");
            return;
        };
        if NSWorkspace::sharedWorkspace().openURL(&ns_url) {
            tracing::info!(%session, %url, "opened a session url");
        } else {
            tracing::warn!(%session, %url, "failed to open a session url");
        }
    }
}
