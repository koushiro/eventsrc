use std::{
    pin::Pin,
    task::{Context, Poll},
};

use bytes::Bytes;
use futures_core::stream::Stream;
use pin_project_lite::pin_project;

use super::SSE_CONTENT_TYPE;
use crate::{
    error::{Error, ErrorKind},
    replayable::BoxBodyStream,
};

pin_project! {
    pub(crate) struct ResponseBodyStream<S> {
        #[pin]
        inner: S,
    }
}

impl<S> Stream for ResponseBodyStream<S>
where
    S: Stream<Item = Result<Bytes, ::reqwest::Error>>,
{
    type Item = Result<Bytes, Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.project();

        match this.inner.poll_next(cx) {
            Poll::Ready(Some(Ok(bytes))) => Poll::Ready(Some(Ok(bytes))),
            Poll::Ready(Some(Err(error))) => Poll::Ready(Some(Err(Error::new(
                ErrorKind::InvalidResponse,
                "invalid response body stream",
            )
            .with_source(error)))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

pub(crate) fn validate_response(response: &::reqwest::Response) -> Result<(), Error> {
    if response.status() != ::reqwest::StatusCode::OK {
        return Err(Error::new(ErrorKind::InvalidResponse, "invalid status code")
            .with_context("status_code", response.status()));
    }

    let Some(header_value) = response.headers().get(::reqwest::header::CONTENT_TYPE) else {
        return Err(Error::new(ErrorKind::InvalidResponse, "missing SSE content type"));
    };

    let Ok(content_type) = header_value.to_str() else {
        return Err(Error::new(ErrorKind::InvalidResponse, "invalid SSE content type")
            .with_context("content_type", String::from_utf8_lossy(header_value.as_bytes())));
    };

    let is_sse = content_type
        .split(';')
        .next()
        .is_some_and(|media_type| media_type.trim().eq_ignore_ascii_case(SSE_CONTENT_TYPE));

    if is_sse {
        Ok(())
    } else {
        Err(Error::new(ErrorKind::InvalidResponse, "invalid SSE content type")
            .with_context("content_type", content_type))
    }
}

pub(crate) fn body_stream(
    response: ::reqwest::Response,
) -> impl Stream<Item = Result<Bytes, Error>> + Send + 'static {
    ResponseBodyStream { inner: response.bytes_stream() }
}

pub(crate) fn into_body_stream(response: ::reqwest::Response) -> BoxBodyStream {
    Box::pin(body_stream(response))
}
