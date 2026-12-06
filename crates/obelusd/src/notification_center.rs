use std::fmt;
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::sync::mpsc::{self, SyncSender};
use std::time::Duration;

use block2::RcBlock;
use obelus_protocol::{SessionSummary, display_path};
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_foundation::{NSBundle, NSError, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNAuthorizationStatus, UNMutableNotificationContent,
    UNNotificationRequest, UNNotificationSettings, UNUserNotificationCenter,
};

use crate::notifier::Notifier;

const PROMPT_PATIENCE: Duration = Duration::from_secs(10 * 60);
const CENTER_PATIENCE: Duration = Duration::from_secs(10);

pub struct NotificationCenterNotifier {
    user_home: Option<PathBuf>,
}

impl NotificationCenterNotifier {
    pub fn for_main_bundle(user_home: Option<PathBuf>) -> Option<Self> {
        NSBundle::mainBundle()
            .bundleIdentifier()
            .map(|_| Self { user_home })
    }
}

impl Notifier for NotificationCenterNotifier {
    fn session_created(&self, session: &SessionSummary) {
        let id = &session.metadata.id;
        let center = UNUserNotificationCenter::currentNotificationCenter();
        let banner = Banner::for_session(session, self.user_home.as_deref());
        let posted = post(&center, &banner);
        let authorization = describe_authorization(&center);
        match posted {
            Ok(()) => tracing::info!(session = %id, %authorization, "posted a notification"),
            Err(error) => tracing::warn!(
                session = %id,
                %error,
                %authorization,
                "failed to post a notification"
            ),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Banner {
    identifier: String,
    title: String,
    body: String,
    thread: String,
}

impl Banner {
    fn for_session(session: &SessionSummary, user_home: Option<&Path>) -> Self {
        let filing = &session.metadata.filing;
        Self {
            identifier: session.metadata.id.to_string(),
            title: filing.title.as_str().to_owned(),
            body: display_path(&filing.group, user_home),
            thread: filing.group.display().to_string(),
        }
    }

    fn request(&self) -> Retained<UNNotificationRequest> {
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(&self.title));
        content.setBody(&NSString::from_str(&self.body));
        content.setThreadIdentifier(&NSString::from_str(&self.thread));
        UNNotificationRequest::requestWithIdentifier_content_trigger(
            &NSString::from_str(&self.identifier),
            &content,
            None,
        )
    }
}

#[derive(Debug, thiserror::Error)]
enum PostError {
    #[error("failed to request notification authorisation: {0}")]
    Authorization(String),
    #[error("notifications are not allowed")]
    NotAllowed,
    #[error("failed to add the notification: {0}")]
    Add(String),
    #[error("the notification center did not answer within {0:?}")]
    NoAnswer(Duration),
}

fn post(center: &UNUserNotificationCenter, banner: &Banner) -> Result<(), PostError> {
    ensure_authorized(center)?;
    let added = await_answer(CENTER_PATIENCE, |answer| {
        let block = RcBlock::new(move |error: *mut NSError| {
            let _receiver_gave_up = answer.try_send(describe_error(error));
        });
        center.addNotificationRequest_withCompletionHandler(&banner.request(), Some(&block));
    })?;
    match added {
        None => Ok(()),
        Some(error) => Err(PostError::Add(error)),
    }
}

fn ensure_authorized(center: &UNUserNotificationCenter) -> Result<(), PostError> {
    match authorization_status(center)? {
        UNAuthorizationStatus::NotDetermined => request_authorization(center),
        UNAuthorizationStatus::Denied => Err(PostError::NotAllowed),
        _ => Ok(()),
    }
}

fn request_authorization(center: &UNUserNotificationCenter) -> Result<(), PostError> {
    let (granted, error) = await_answer(PROMPT_PATIENCE, |answer| {
        let block = RcBlock::new(move |granted: Bool, error: *mut NSError| {
            let _receiver_gave_up = answer.try_send((granted.as_bool(), describe_error(error)));
        });
        center.requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
            &block,
        );
    })?;
    match (granted, error) {
        (_, Some(error)) => Err(PostError::Authorization(error)),
        (false, None) => Err(PostError::NotAllowed),
        (true, None) => Ok(()),
    }
}

fn authorization_status(
    center: &UNUserNotificationCenter,
) -> Result<UNAuthorizationStatus, PostError> {
    await_answer(CENTER_PATIENCE, |answer| {
        let block = RcBlock::new(move |settings: NonNull<UNNotificationSettings>| {
            let status = unsafe { settings.as_ref() }.authorizationStatus();
            let _receiver_gave_up = answer.try_send(status);
        });
        center.getNotificationSettingsWithCompletionHandler(&block);
    })
}

fn describe_authorization(center: &UNUserNotificationCenter) -> String {
    match authorization_status(center) {
        Ok(status) => AuthorizationStatus(status).to_string(),
        Err(error) => error.to_string(),
    }
}

fn describe_error(error: *mut NSError) -> Option<String> {
    unsafe { error.as_ref() }.map(|error| error.localizedDescription().to_string())
}

fn await_answer<T>(patience: Duration, ask: impl FnOnce(SyncSender<T>)) -> Result<T, PostError> {
    let (answer, answered) = mpsc::sync_channel(1);
    ask(answer);
    answered
        .recv_timeout(patience)
        .map_err(|_| PostError::NoAnswer(patience))
}

struct AuthorizationStatus(UNAuthorizationStatus);

impl fmt::Display for AuthorizationStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            UNAuthorizationStatus::NotDetermined => f.write_str("not-determined"),
            UNAuthorizationStatus::Denied => f.write_str("denied"),
            UNAuthorizationStatus::Authorized => f.write_str("authorized"),
            UNAuthorizationStatus::Provisional => f.write_str("provisional"),
            UNAuthorizationStatus::Ephemeral => f.write_str("ephemeral"),
            UNAuthorizationStatus(unknown) => write!(f, "unknown-{unknown}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::{annotate_filing, summary};

    use super::*;

    #[test]
    fn a_banner_shows_the_session_title_over_its_group_as_the_header_does_and_threads_by_group() {
        let session = summary(
            "ob-abc123",
            "2026-12-06T10:00:00Z",
            annotate_filing("Spec for review", "/Users/me/src/obelus"),
        );

        assert_eq!(
            Banner::for_session(&session, Some(Path::new("/Users/me"))),
            Banner {
                identifier: "ob-abc123".into(),
                title: "Spec for review".into(),
                body: "~/src/obelus".into(),
                thread: "/Users/me/src/obelus".into(),
            }
        );
    }

    #[test]
    fn a_main_bundle_without_an_identifier_has_no_notifier() {
        assert!(NotificationCenterNotifier::for_main_bundle(None).is_none());
    }

    #[test]
    fn authorization_statuses_are_logged_as_words() {
        let logged: Vec<_> = [0, 1, 2, 3, 4, 9]
            .map(|raw| AuthorizationStatus(UNAuthorizationStatus(raw)).to_string())
            .into();

        assert_eq!(
            logged,
            [
                "not-determined",
                "denied",
                "authorized",
                "provisional",
                "ephemeral",
                "unknown-9"
            ]
        );
    }
}
