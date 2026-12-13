use obelus_protocol::SessionUrl;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};

pub trait SessionOpener: Send + Sync {
    fn open(&self, url: &SessionUrl);
}

pub struct WorkspaceSessionOpener;

impl SessionOpener for WorkspaceSessionOpener {
    fn open(&self, url: &SessionUrl) {
        let Some(ns_url) = NSURL::URLWithString(&NSString::from_str(&url.to_string())) else {
            let session = url.session();
            tracing::error!(%session, %url, "cannot open a session url that NSURL refuses");
            return;
        };
        log_open_outcome(url, NSWorkspace::sharedWorkspace().openURL(&ns_url));
    }
}

fn log_open_outcome(url: &SessionUrl, opened: bool) {
    let session = url.session();
    if opened {
        tracing::info!(%session, %url, "opened a session url");
    } else {
        tracing::warn!(%session, %url, "failed to open a session url");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::logged_by;

    #[test]
    fn an_opened_url_is_logged_in_the_shape_the_notification_smoke_script_waits_for() {
        let url = "obelus://session/ob-abc123".parse().unwrap();

        let log = logged_by(|| log_open_outcome(&url, true));

        assert!(
            log.contains("opened a session url session=ob-abc123 url=obelus://session/ob-abc123"),
            "{log}"
        );
    }
}
