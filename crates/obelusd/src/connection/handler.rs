use std::collections::BTreeSet;
use std::sync::Arc;

use obelus_protocol::{Event, Request, Response, SessionId, SessionSummary};
use tokio::sync::broadcast;
use tokio::task::JoinError;

use crate::queue::Queue;
use crate::store::{Created, StoreError};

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
    let answered = match request {
        Request::Create(new_session) => {
            attempt(queue, "failed to store session".to_owned(), move |queue| {
                queue.create(new_session)
            })
            .await?
            .map(|created| match created {
                Created::Published(session) => Response::Created {
                    id: session.metadata.id,
                },
                Created::Staged(id) => {
                    staged.insert(id.clone());
                    Response::Created { id }
                }
            })
        }
        Request::Attach { id, name, data } => {
            if !staged.contains(&id) {
                return Ok(unknown_session(id));
            }
            let context = format!("failed to store an attachment of {id}");
            attempt(queue, context, move |queue| queue.attach(&id, name, &data))
                .await?
                .map(|()| Response::Attached)
        }
        Request::Commit { id } => {
            if !staged.contains(&id) {
                return Ok(unknown_session(id));
            }
            let committing = id.clone();
            attempt(queue, format!("failed to commit {id}"), move |queue| {
                queue.commit(&committing)
            })
            .await?
            .map(|()| {
                staged.remove(&id);
                Response::Committed
            })
        }
        Request::Attachment { id, name } => {
            let context = format!("failed to read an attachment of {id}");
            attempt(queue, context, move |queue| queue.attachment(&id, &name))
                .await?
                .map(|(kind, data)| Response::Attachment { kind, data })
        }
        Request::Get { id } => {
            let context = format!("failed to read session {id}");
            attempt(queue, context, move |queue| queue.get(&id))
                .await?
                .map(|session| Response::Session {
                    session: Box::new(session),
                })
        }
        Request::Decide { id, ruling } => {
            let context = format!("failed to record the decision on {id}");
            attempt(queue, context, move |queue| queue.decide(&id, ruling))
                .await?
                .map(|decision| Response::Decided { decision })
        }
        Request::Decision { id } => {
            let context = format!("failed to read the decision on {id}");
            attempt(queue, context, move |queue| queue.decision(&id))
                .await?
                .map(|decision| match decision {
                    Some(decision) => Response::Decided { decision },
                    None => Response::Pending,
                })
        }
        Request::Mark { id, read } => {
            let context = format!("failed to mark {id}");
            attempt(queue, context, move |queue| queue.mark(&id, read))
                .await?
                .map(|()| Response::Marked)
        }
        Request::List => Ok(Response::Sessions {
            sessions: off_the_runtime(queue, Queue::list).await?,
        }),
        Request::Subscribe => {
            let (sessions, events) = off_the_runtime(queue, Queue::subscribe).await?;
            return Ok(Reply::Stream { sessions, events });
        }
    };
    let response = answered.unwrap_or_else(|refusal| refusal);
    Ok(Reply::Once(Box::new(response)))
}

fn unknown_session(id: SessionId) -> Reply {
    Reply::Once(Box::new(
        StoreError::UnknownSession(id).into_response("unknown session"),
    ))
}

async fn attempt<T: Send + 'static>(
    queue: &Arc<Queue>,
    context: String,
    operation: impl FnOnce(&Queue) -> Result<T, StoreError> + Send + 'static,
) -> Result<Result<T, Response>, JoinError> {
    let outcome = off_the_runtime(queue, operation).await?;
    Ok(outcome.map_err(|error| error.into_response(&context)))
}

async fn off_the_runtime<T: Send + 'static>(
    queue: &Arc<Queue>,
    operation: impl FnOnce(&Queue) -> T + Send + 'static,
) -> Result<T, JoinError> {
    let queue = Arc::clone(queue);
    tokio::task::spawn_blocking(move || operation(&queue)).await
}
