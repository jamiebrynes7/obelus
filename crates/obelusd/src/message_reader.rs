use std::io;

use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt};

#[derive(Debug, PartialEq, Eq)]
pub enum Incoming {
    Message(String),
    NotUtf8,
    TooLarge,
    Closed,
}

pub async fn read_message<R>(reader: &mut R, limit: usize) -> io::Result<Incoming>
where
    R: AsyncBufRead + Unpin,
{
    let limit_with_newline = u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1);
    let mut line = Vec::new();
    let read = (&mut *reader)
        .take(limit_with_newline)
        .read_until(b'\n', &mut line)
        .await?;
    if read == 0 {
        return Ok(Incoming::Closed);
    }
    if line.last() == Some(&b'\n') {
        line.pop();
    } else if line.len() > limit {
        return Ok(Incoming::TooLarge);
    }
    Ok(String::from_utf8(line).map_or(Incoming::NotUtf8, Incoming::Message))
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn read_all(mut input: &[u8], limit: usize) -> Vec<Incoming> {
        let mut messages = Vec::new();
        loop {
            let incoming = read_message(&mut input, limit).await.unwrap();
            let done = matches!(incoming, Incoming::Closed | Incoming::TooLarge);
            messages.push(incoming);
            if done {
                return messages;
            }
        }
    }

    fn message(text: &str) -> Incoming {
        Incoming::Message(text.to_owned())
    }

    #[tokio::test]
    async fn splits_messages_on_newlines() {
        assert_eq!(
            read_all(b"one\ntwo\n", 8).await,
            [message("one"), message("two"), Incoming::Closed]
        );
    }

    #[tokio::test]
    async fn a_message_of_exactly_the_limit_is_accepted() {
        assert_eq!(
            read_all(b"abcd\nef\n", 4).await,
            [message("abcd"), message("ef"), Incoming::Closed]
        );
    }

    #[tokio::test]
    async fn a_message_one_byte_over_the_limit_is_too_large() {
        assert_eq!(read_all(b"abcde\n", 4).await, [Incoming::TooLarge]);
    }

    #[tokio::test]
    async fn a_newline_free_stream_stops_at_the_limit() {
        assert_eq!(read_all(&[b'a'; 1000], 4).await, [Incoming::TooLarge]);
    }

    #[tokio::test]
    async fn a_final_message_without_a_newline_is_still_read() {
        assert_eq!(
            read_all(b"one\ntail", 8).await,
            [message("one"), message("tail"), Incoming::Closed]
        );
    }

    #[tokio::test]
    async fn invalid_utf8_is_reported_and_reading_continues() {
        assert_eq!(
            read_all(b"\xff\xfe\nnext\n", 8).await,
            [Incoming::NotUtf8, message("next"), Incoming::Closed]
        );
    }
}
