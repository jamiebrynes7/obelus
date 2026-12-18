use std::collections::BTreeSet;
use std::sync::Arc;

use obelus_protocol::{
    ErrorCode, Event, NewSession, Request, Response, SessionId, SessionSummary, Subject,
};
use tokio::sync::broadcast;
use tokio::task::JoinError;

use crate::queue::Queue;
use crate::store::{AttachmentError, Created, StoreError};

pub type StagedByThisConnection = BTreeSet<SessionId>;

pub enum Reply {
    Once(Box<Response>),
    Stream {
        sessions: Vec<SessionSummary>,
        events: broadcast::Receiver<Event>,
    },
}

pub async fn handle(
    request: Request,
    queue: &Arc<Queue>,
    staged: &mut StagedByThisConnection,
) -> Result<Reply, JoinError> {
    let response = match request {
        Request::Create(new_session) => {
            if let Some(reason) = unfileable(&new_session) {
                return Ok(Reply::Once(Box::new(Response::Error {
                    code: ErrorCode::MalformedRequest,
                    message: format!("malformed request: {reason}"),
                })));
            }
            if has_blank_description(&new_session) {
                return Ok(Reply::Once(Box::new(Response::Error {
                    code: ErrorCode::UnusableContent,
                    message: "a description must not be blank".to_owned(),
                })));
            }
            match off_the_runtime(queue, move |queue| queue.create(new_session)).await? {
                Ok(Created::Published(session)) => Response::Created {
                    id: session.metadata.id,
                },
                Ok(Created::Staged(id)) => {
                    staged.insert(id.clone());
                    Response::Created { id }
                }
                Err(error) => failure("failed to store session", error),
            }
        }
        Request::Attach { id, name, data } => {
            if !staged.contains(&id) {
                return Ok(unknown_session(id));
            }
            let attached = {
                let id = id.clone();
                off_the_runtime(queue, move |queue| queue.attach(&id, name, &data)).await?
            };
            match attached {
                Ok(()) => Response::Attached,
                Err(error) => failure(&format!("failed to store an attachment of {id}"), error),
            }
        }
        Request::Commit { id } => {
            if !staged.contains(&id) {
                return Ok(unknown_session(id));
            }
            let committed = {
                let id = id.clone();
                off_the_runtime(queue, move |queue| queue.commit(&id)).await?
            };
            match committed {
                Ok(()) => {
                    staged.remove(&id);
                    Response::Committed
                }
                Err(error) => failure(&format!("failed to commit {id}"), error),
            }
        }
        Request::Attachment { id, name } => {
            let fetched = {
                let id = id.clone();
                off_the_runtime(queue, move |queue| queue.attachment(&id, &name)).await?
            };
            match fetched {
                Ok((kind, data)) => Response::Attachment { kind, data },
                Err(error) => failure(&format!("failed to read an attachment of {id}"), error),
            }
        }
        Request::Get { id } => {
            let fetched = {
                let id = id.clone();
                off_the_runtime(queue, move |queue| queue.get(&id)).await?
            };
            match fetched {
                Ok(session) => Response::Session {
                    session: Box::new(session),
                },
                Err(error) => failure(&format!("failed to read session {id}"), error),
            }
        }
        Request::Decide { id, ruling } => {
            let decided = {
                let id = id.clone();
                off_the_runtime(queue, move |queue| queue.decide(&id, ruling)).await?
            };
            match decided {
                Ok(decision) => Response::Decided { decision },
                Err(error) => failure(&format!("failed to record the decision on {id}"), error),
            }
        }
        Request::Decision { id } => {
            let fetched = {
                let id = id.clone();
                off_the_runtime(queue, move |queue| queue.decision(&id)).await?
            };
            match fetched {
                Ok(Some(decision)) => Response::Decided { decision },
                Ok(None) => Response::Pending,
                Err(error) => failure(&format!("failed to read the decision on {id}"), error),
            }
        }
        Request::Mark { id, read } => {
            let marked = {
                let id = id.clone();
                off_the_runtime(queue, move |queue| queue.mark(&id, read)).await?
            };
            match marked {
                Ok(()) => Response::Marked,
                Err(error) => failure(&format!("failed to mark {id}"), error),
            }
        }
        Request::List => Response::Sessions {
            sessions: off_the_runtime(queue, Queue::list).await?,
        },
        Request::Subscribe => {
            let (sessions, events) = off_the_runtime(queue, Queue::subscribe).await?;
            return Ok(Reply::Stream { sessions, events });
        }
    };
    Ok(Reply::Once(Box::new(response)))
}

fn unfileable(new_session: &NewSession) -> Option<&'static str> {
    unfileable_description(new_session).or_else(|| unfileable_attachments(new_session))
}

fn unfileable_description(new_session: &NewSession) -> Option<&'static str> {
    let carries_description = new_session.description.is_some();
    (carries_description && new_session.filing.subject != Subject::Review)
        .then_some("only a review carries a description")
}

fn has_blank_description(new_session: &NewSession) -> bool {
    new_session
        .description
        .as_deref()
        .is_some_and(|description| description.trim().is_empty())
}

fn unfileable_attachments(new_session: &NewSession) -> Option<&'static str> {
    let carries_attachments = !new_session.attachments.is_empty();
    (carries_attachments && new_session.filing.subject == Subject::Review)
        .then_some("a review carries no attachments")
}

fn unknown_session(id: SessionId) -> Reply {
    Reply::Once(Box::new(Response::Error {
        code: ErrorCode::UnknownSession,
        message: StoreError::UnknownSession(id).to_string(),
    }))
}

async fn off_the_runtime<T: Send + 'static>(
    queue: &Arc<Queue>,
    operation: impl FnOnce(&Queue) -> T + Send + 'static,
) -> Result<T, JoinError> {
    let queue = Arc::clone(queue);
    tokio::task::spawn_blocking(move || operation(&queue)).await
}

fn failure(context: &str, error: StoreError) -> Response {
    match error {
        StoreError::UnknownSession(_) => Response::Error {
            code: ErrorCode::UnknownSession,
            message: error.to_string(),
        },
        StoreError::AlreadyDecided(_) => Response::Error {
            code: ErrorCode::AlreadyDecided,
            message: error.to_string(),
        },
        StoreError::Attachment(_, ref refusal) => match refusal {
            AttachmentError::Unusable { .. } => Response::Error {
                code: ErrorCode::UnusableContent,
                message: error.to_string(),
            },
            AttachmentError::Undeclared(_)
            | AttachmentError::AlreadyAttached(_)
            | AttachmentError::BeingAttached(_)
            | AttachmentError::NotAllAttached(_)
            | AttachmentError::Unknown(_) => malformed(&error),
        },
        StoreError::MisfittingAnchor(..) | StoreError::DeclaredTwice(_) => malformed(&error),
        StoreError::Storage(source) => {
            tracing::error!(context, error = %source, "storage failure");
            Response::Error {
                code: ErrorCode::Storage,
                message: format!("{context}: {source}"),
            }
        }
    }
}

fn malformed(error: &StoreError) -> Response {
    Response::Error {
        code: ErrorCode::MalformedRequest,
        message: format!("malformed request: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use obelus_protocol::{ErrorCode, Response};

    use super::failure;
    use crate::store::StoreError;

    #[test]
    fn a_storage_failure_is_coded_storage_and_keeps_its_context() {
        let response = failure(
            "failed to store session",
            StoreError::Storage(io::Error::other("disk full")),
        );

        assert_eq!(
            response,
            Response::Error {
                code: ErrorCode::Storage,
                message: "failed to store session: disk full".to_owned(),
            }
        );
    }
}
