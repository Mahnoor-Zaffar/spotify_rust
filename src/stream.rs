//! `GET /api/stream/:id` — audio bytes from RustFS, with HTTP Range support so
//! `<audio>` can seek (D-004). Server-only.

use crate::state::AppState;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use uuid::Uuid;

pub async fn audio(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let key = match crate::queries::track_audio(&state.db, id).await {
        Ok(Some(key)) => key,
        Ok(None) => return StatusCode::NOT_FOUND.into_response(),
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };

    let head = match state.storage.head(&key).await {
        Ok(head) => head,
        Err(e) => return (StatusCode::BAD_GATEWAY, e).into_response(),
    };

    let requested = headers
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| parse_range(value, head.len));

    let (status, body, len, content_range) = match requested {
        Some((start, end)) => {
            let range = format!("bytes={start}-{end}");
            match state.storage.body(&key, Some(range)).await {
                Ok((stream, len)) => (
                    StatusCode::PARTIAL_CONTENT,
                    stream_body(stream),
                    len,
                    Some(format!("bytes {start}-{end}/{}", head.len)),
                ),
                Err(e) => return (StatusCode::BAD_GATEWAY, e).into_response(),
            }
        }
        None => match state.storage.body(&key, None).await {
            Ok((stream, len)) => (StatusCode::OK, stream_body(stream), len, None),
            Err(e) => return (StatusCode::BAD_GATEWAY, e).into_response(),
        },
    };

    let mut response = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, head.content_type)
        .header(header::CONTENT_LENGTH, len)
        .header(header::ACCEPT_RANGES, "bytes");

    if let Some(content_range) = content_range {
        response = response.header(header::CONTENT_RANGE, content_range);
    }

    response
        .body(body)
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn stream_body(stream: aws_sdk_s3::primitives::ByteStream) -> Body {
    Body::from_stream(tokio_util::io::ReaderStream::new(stream.into_async_read()))
}

/// Single `bytes=` range only; anything else (multi-range, malformed) is served
/// as the whole file, which is always a legal answer.
pub fn parse_range(value: &str, total: u64) -> Option<(u64, u64)> {
    let spec = value.strip_prefix("bytes=")?;
    let (start, end) = spec.trim().split_once('-')?;
    if total == 0 {
        return None;
    }

    let (start, end) = if start.is_empty() {
        let suffix: u64 = end.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        (total.saturating_sub(suffix), total - 1)
    } else {
        let start: u64 = start.parse().ok()?;
        let end = if end.is_empty() {
            total - 1
        } else {
            end.parse::<u64>().ok()?.min(total - 1)
        };
        (start, end)
    };

    (start <= end && start < total).then_some((start, end))
}

#[cfg(test)]
mod tests {
    use super::parse_range;

    #[test]
    fn range_forms() {
        assert_eq!(parse_range("bytes=0-", 1000), Some((0, 999)));
        assert_eq!(parse_range("bytes=0-499", 1000), Some((0, 499)));
        assert_eq!(parse_range("bytes=500-", 1000), Some((500, 999)));
        assert_eq!(parse_range("bytes=-200", 1000), Some((800, 999)));
        // past the end clamps instead of failing
        assert_eq!(parse_range("bytes=900-5000", 1000), Some((900, 999)));
        // rejected: served as the whole file
        assert_eq!(parse_range("bytes=1000-", 1000), None);
        assert_eq!(parse_range("bytes=500-100", 1000), None);
        assert_eq!(parse_range("bytes=0-1,5-9", 1000), None);
        assert_eq!(parse_range("items=0-1", 1000), None);
        assert_eq!(parse_range("bytes=abc-", 1000), None);
    }
}
