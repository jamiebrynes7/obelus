use std::sync::Arc;

use obelus_protocol::{Event, Request, Response, SessionSummary};
use tokio::sync::broadcast;
use tokio::task::JoinError;

use crate::queue::{Queue, QueueError};

pub enum Reply {
    Once(Response),
    Stream {
        sessions: Vec<SessionSummary>,
        events: broadcast::Receiver<Event>,
    },
}

pub async fn handle(request: Request, queue: &Arc<Queue>) -> Result<Reply, JoinError> {
    let response = match request {
        Request::Create(new_session) => {
            match off_the_runtime(queue, move |queue| queue.create(new_session)).await? {
                Ok(metadata) => Response::Created { id: metadata.id },
                Err(error) => failure("failed to store session", error),
            }
        }
        Request::Get { id } => {
            let read = {
                let id = id.clone();
                off_the_runtime(queue, move |queue| queue.get(&id)).await?
            };
            match read {
                Ok(session) => Response::Session { session },
                Err(error) => failure(&format!("failed to read session {id}"), error),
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
    Ok(Reply::Once(response))
}

async fn off_the_runtime<T: Send + 'static>(
    queue: &Arc<Queue>,
    operation: impl FnOnce(&Queue) -> T + Send + 'static,
) -> Result<T, JoinError> {
    let queue = Arc::clone(queue);
    tokio::task::spawn_blocking(move || operation(&queue)).await
}

fn failure(context: &str, error: QueueError) -> Response {
    match error {
        QueueError::UnknownSession(_) => Response::Error {
            message: error.to_string(),
        },
        QueueError::Storage(source) => {
            tracing::error!(context, error = %source, "storage failure");
            Response::Error {
                message: format!("{context}: {source}"),
            }
        }
    }
}
