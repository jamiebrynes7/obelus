use std::fmt;
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::mpsc::{self, SyncSender};
use std::time::Duration;

use block2::{DynBlock, RcBlock};
use obelus_protocol::{SessionId, SessionSummary, SessionUrl, display_path};
use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send};
use objc2_foundation::{NSArray, NSBundle, NSDictionary, NSError, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNAuthorizationStatus, UNMutableNotificationContent,
    UNNotificationContent, UNNotificationDefaultActionIdentifier, UNNotificationRequest,
    UNNotificationResponse, UNNotificationSettings, UNUserNotificationCenter,
    UNUserNotificationCenterDelegate,
};

use crate::notifier::Notifier;
use crate::session_opener::SessionOpener;

const SESSION_URL_KEY: &str = "url";

const PROMPT_PATIENCE: Duration = Duration::from_secs(10 * 60);
const CENTER_PATIENCE: Duration = Duration::from_secs(10);

pub struct NotificationCenter {
    user_home: Option<PathBuf>,
}

impl NotificationCenter {
    pub fn for_main_bundle(user_home: Option<PathBuf>) -> Option<Self> {
        NSBundle::mainBundle()
            .bundleIdentifier()
            .map(|_| Self { user_home })
    }

    pub fn withdraw_all_delivered(&self) {
        UNUserNotificationCenter::currentNotificationCenter().removeAllDeliveredNotifications();
    }

    pub fn route_clicks_to(&self, opener: Arc<dyn SessionOpener>) -> ClickRouting {
        let router = ClickRouter::new(opener);
        UNUserNotificationCenter::currentNotificationCenter()
            .setDelegate(Some(ProtocolObject::from_ref(&*router)));
        ClickRouting {
            _router_the_center_holds_weakly: router,
        }
    }
}

#[must_use = "clicks are routed only while the routing is held"]
pub struct ClickRouting {
    _router_the_center_holds_weakly: Retained<ClickRouter>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[ivars = Arc<dyn SessionOpener>]
    struct ClickRouter;

    unsafe impl NSObjectProtocol for ClickRouter {}

    unsafe impl UNUserNotificationCenterDelegate for ClickRouter {
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive_response(
            &self,
            _center: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            done: &DynBlock<dyn Fn()>,
        ) {
            let request = response.notification().request();
            route_click(
                &response.actionIdentifier(),
                &request.content(),
                &**self.ivars(),
            );
            done.call(());
        }
    }
);

impl ClickRouter {
    fn new(opener: Arc<dyn SessionOpener>) -> Retained<Self> {
        let router = Self::alloc().set_ivars(opener);
        unsafe { msg_send![super(router), init] }
    }
}

fn route_click(action: &NSString, content: &UNNotificationContent, opener: &dyn SessionOpener) {
    if action != unsafe { UNNotificationDefaultActionIdentifier } {
        tracing::debug!(%action, "ignoring a notification action that is not a click");
        return;
    }
    match session_url_of(content) {
        Ok(url) => opener.open(&url),
        Err(unroutable) => tracing::warn!(%unroutable, "cannot route a notification click"),
    }
}

#[derive(Debug, thiserror::Error)]
enum UnroutableClick {
    #[error("the notification carries no session url")]
    NoUrl,
    #[error(transparent)]
    InvalidUrl(#[from] obelus_protocol::InvalidSessionUrl),
}

fn carry_session_url(content: &UNMutableNotificationContent, url: &str) {
    let user_info = NSDictionary::<NSString, NSString>::from_slices(
        &[&*NSString::from_str(SESSION_URL_KEY)],
        &[&*NSString::from_str(url)],
    );
    unsafe { content.setUserInfo(user_info.cast_unchecked()) };
}

fn session_url_of(content: &UNNotificationContent) -> Result<SessionUrl, UnroutableClick> {
    let url = content
        .userInfo()
        .objectForKey(&NSString::from_str(SESSION_URL_KEY))
        .and_then(|url| url.downcast::<NSString>().ok())
        .ok_or(UnroutableClick::NoUrl)?;
    Ok(url.to_string().parse()?)
}

impl Notifier for NotificationCenter {
    fn session_created(&self, session: &SessionSummary) {
        let id = &session.metadata.id;
        let center = UNUserNotificationCenter::currentNotificationCenter();
        let banner = Banner::for_session(session, self.user_home.as_deref());
        let posted = post(&center, &banner);
        log_post_outcome(id, posted, &describe_authorization(&center));
    }

    fn session_decided(&self, session: &SessionSummary) {
        withdraw_delivered(&session.metadata.id);
    }

    fn session_pruned(&self, id: &SessionId) {
        withdraw_delivered(id);
    }
}

fn log_post_outcome(id: &SessionId, posted: Result<(), PostError>, authorization: &str) {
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

fn withdraw_delivered(id: &SessionId) {
    UNUserNotificationCenter::currentNotificationCenter()
        .removeDeliveredNotificationsWithIdentifiers(&banner_identifiers_of(id));
    tracing::debug!(session = %id, "withdrew any delivered notification");
}

fn banner_identifier_of(id: &SessionId) -> String {
    id.to_string()
}

fn banner_identifiers_of(id: &SessionId) -> Retained<NSArray<NSString>> {
    NSArray::from_retained_slice(&[NSString::from_str(&banner_identifier_of(id))])
}

#[derive(Debug, PartialEq, Eq)]
struct Banner {
    identifier: String,
    title: String,
    body: String,
    thread: String,
    url: SessionUrl,
}

impl Banner {
    fn for_session(session: &SessionSummary, user_home: Option<&Path>) -> Self {
        let filing = &session.metadata.filing;
        Self {
            identifier: banner_identifier_of(&session.metadata.id),
            title: filing.title.as_str().to_owned(),
            body: display_path(&filing.group, user_home),
            thread: filing.group.display().to_string(),
            url: SessionUrl::of(session.metadata.id.clone()),
        }
    }

    fn request(&self) -> Retained<UNNotificationRequest> {
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(&self.title));
        content.setBody(&NSString::from_str(&self.body));
        content.setThreadIdentifier(&NSString::from_str(&self.thread));
        carry_session_url(&content, &self.url.to_string());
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
    use std::sync::Mutex;

    use objc2::{ClassType, ProtocolType};

    use obelus_protocol::test_support::{annotate_filing, summary};

    use super::*;
    use crate::test_support::logged_by;

    #[derive(Default)]
    struct RecordingOpener {
        opened: Mutex<Vec<SessionUrl>>,
    }

    impl SessionOpener for RecordingOpener {
        fn open(&self, url: &SessionUrl) {
            self.opened.lock().unwrap().push(url.clone());
        }
    }

    fn respond(action: &NSString, content: &UNNotificationContent) -> Vec<SessionUrl> {
        let opener = RecordingOpener::default();
        route_click(action, content, &opener);
        opener.opened.into_inner().unwrap()
    }

    fn click(content: &UNNotificationContent) -> Vec<SessionUrl> {
        respond(unsafe { UNNotificationDefaultActionIdentifier }, content)
    }

    fn content_carrying(url: &str) -> Retained<UNMutableNotificationContent> {
        let content = UNMutableNotificationContent::new();
        carry_session_url(&content, url);
        content
    }

    #[test]
    fn clicking_a_session_banner_opens_that_sessions_url() {
        let session = summary(
            "ob-abc123",
            "2026-12-06T10:00:00Z",
            annotate_filing("Spec for review", "/Users/me/src/obelus"),
        );
        let request = Banner::for_session(&session, None).request();

        assert_eq!(
            click(&request.content()),
            ["obelus://session/ob-abc123".parse().unwrap()]
        );
    }

    #[test]
    fn a_withdrawal_names_the_request_identifier_its_banner_was_posted_under() {
        let session = summary(
            "ob-abc123",
            "2026-12-06T10:00:00Z",
            annotate_filing("Spec for review", "/Users/me/src/obelus"),
        );
        let request = Banner::for_session(&session, None).request();

        assert_eq!(
            banner_identifiers_of(&session.metadata.id).to_vec(),
            [request.identifier()]
        );
    }

    #[test]
    fn clicking_a_notification_without_a_session_url_opens_nothing() {
        assert_eq!(click(&UNMutableNotificationContent::new()), []);
        assert_eq!(click(&content_carrying("https://example.com")), []);
    }

    #[test]
    fn a_response_other_than_a_click_opens_nothing() {
        let dismissed = NSString::from_str("com.apple.UNNotificationDismissActionIdentifier");

        assert_eq!(
            respond(&dismissed, &content_carrying("obelus://session/ob-abc123")),
            []
        );
    }

    #[test]
    fn the_click_router_answers_the_centers_response_callback() {
        let router = ClickRouter::new(Arc::new(RecordingOpener::default()));

        assert!(router.respondsToSelector(objc2::sel!(
            userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:
        )));
        assert!(
            ClickRouter::class().conforms_to(
                <dyn UNUserNotificationCenterDelegate>::protocol()
                    .expect("the delegate protocol is registered")
            )
        );
    }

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
                url: "obelus://session/ob-abc123".parse().unwrap(),
            }
        );
    }

    #[test]
    fn a_main_bundle_without_an_identifier_has_no_notifier() {
        assert!(NotificationCenter::for_main_bundle(None).is_none());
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

    #[test]
    fn a_post_is_logged_in_the_shape_the_notification_smoke_script_waits_for() {
        let id = SessionId::try_from("ob-abc123".to_owned()).unwrap();
        let authorized = AuthorizationStatus(UNAuthorizationStatus::Authorized).to_string();

        let log = logged_by(|| log_post_outcome(&id, Ok(()), &authorized));

        assert!(
            log.contains("posted a notification session=ob-abc123 authorization=authorized"),
            "{log}"
        );
    }

    #[test]
    fn a_failed_post_is_logged_in_the_shape_the_notification_smoke_script_waits_for() {
        let id = SessionId::try_from("ob-abc123".to_owned()).unwrap();

        let log = logged_by(|| log_post_outcome(&id, Err(PostError::NotAllowed), "denied"));

        assert!(
            log.contains("failed to post a notification session=ob-abc123 "),
            "{log}"
        );
    }
}
