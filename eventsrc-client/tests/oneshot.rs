use bytes::Bytes;
use eventsrc_client::{
    error::{Error, ErrorKind},
    oneshot::{EventSource, EventSourceExt as _},
};
use futures_util::{FutureExt, StreamExt, stream};
use reqwest::{Body, Response};

#[test]
fn consumes_valid_sse_body_stream() {
    let bytes = b"data: hello\n\ndata: world\n\n".to_vec();
    let stream = stream::iter([Ok::<Bytes, Error>(bytes.into())]);
    let stream = EventSource::new(stream);

    let items = stream.collect::<Vec<_>>().now_or_never().expect("test stream should not pend");
    let items = items.into_iter().map(Result::unwrap).collect::<Vec<_>>();

    assert_eq!(items.len(), 2);
    assert_eq!(items[0].event(), "message");
    assert_eq!(items[0].data(), "hello");
    assert_eq!(items[0].id(), "");
    assert_eq!(items[1].event(), "message");
    assert_eq!(items[1].data(), "world");
    assert_eq!(items[1].id(), "");
}

#[test]
fn response_extension_builds_event_source() {
    let response = build_mock_response(
        http::StatusCode::OK,
        Some("text/event-stream"),
        b"data: hello world\n\n".to_vec(),
    );

    let stream = response.event_source().unwrap();
    let items = stream.collect::<Vec<_>>().now_or_never().expect("test stream should not pend");
    let items = items.into_iter().map(Result::unwrap).collect::<Vec<_>>();

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].data(), "hello world");
}

#[test]
fn response_extension_rejects_invalid_status() {
    let response = build_mock_response(
        http::StatusCode::BAD_REQUEST,
        Some("text/event-stream"),
        b"data: ignored\n\n".to_vec(),
    );

    let error = response.event_source().unwrap_err();

    match error.kind() {
        ErrorKind::InvalidResponse => assert_eq!(error.message(), "invalid status code"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn response_extension_rejects_invalid_content_type() {
    let response = build_mock_response(
        http::StatusCode::OK,
        Some("application/json"),
        b"data: ignored\n\n".to_vec(),
    );

    let error = response.event_source().unwrap_err();

    match error.kind() {
        ErrorKind::InvalidResponse => assert_eq!(error.message(), "invalid SSE content type"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn event_source_is_send() {
    fn assert_send<T: Send>() {}

    assert_send::<EventSource>();
}

#[test]
fn response_extension_accepts_case_insensitive_content_type_with_params() {
    let response = build_mock_response(
        http::StatusCode::OK,
        Some("Text/Event-Stream; charset=utf-8"),
        b"data: hello\n\n".to_vec(),
    );

    let stream = response.event_source().unwrap();
    let items = stream.collect::<Vec<_>>().now_or_never().expect("test stream should not pend");
    let items = items.into_iter().map(Result::unwrap).collect::<Vec<_>>();

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].data(), "hello");
}

#[test]
fn response_extension_rejects_embedded_sse_substring_content_type() {
    let response = build_mock_response(
        http::StatusCode::OK,
        Some("text/plain; fallback=text/event-stream"),
        b"data: ignored\n\n".to_vec(),
    );

    let error = response.event_source().unwrap_err();

    assert_eq!(error.kind(), ErrorKind::InvalidResponse);
    assert_eq!(error.message(), "invalid SSE content type");
}

#[test]
fn response_extension_rejects_missing_content_type() {
    let response = build_mock_response(http::StatusCode::OK, None, b"data: ignored\n\n".to_vec());

    let error = response.event_source().unwrap_err();

    assert_eq!(error.kind(), ErrorKind::InvalidResponse);
    assert_eq!(error.message(), "missing SSE content type");
}

#[test]
fn response_extension_rejects_non_utf8_content_type_as_invalid() {
    let header = http::HeaderValue::from_bytes(b"text/\xff").unwrap();
    let response = Response::from(
        http::Response::builder()
            .status(http::StatusCode::OK)
            .header(http::header::CONTENT_TYPE, header)
            .body(Body::from(b"data: ignored\n\n".to_vec()))
            .unwrap(),
    );

    let error = response.event_source().unwrap_err();

    assert_eq!(error.kind(), ErrorKind::InvalidResponse);
    assert_eq!(error.message(), "invalid SSE content type");
}

#[test]
fn protocol_error_preserves_error_source_chain() {
    let bytes = vec![b'd', b'a', b't', b'a', b':', b' ', 0xff, b'\n', b'\n'];
    let stream = stream::iter([Ok::<Bytes, Error>(bytes.into())]);
    let mut stream = EventSource::new(stream);

    let error = stream
        .next()
        .now_or_never()
        .expect("test stream should not pend")
        .unwrap()
        .unwrap_err();

    assert_eq!(error.kind(), ErrorKind::Protocol);
    let protocol_source = std::error::Error::source(&error).expect("protocol error source");
    assert!(protocol_source.source().is_some(), "utf8 error source should be preserved");
}

fn build_mock_response(
    status: http::StatusCode,
    content_type: Option<&str>,
    body: Vec<u8>,
) -> Response {
    let mut builder = http::Response::builder().status(status);

    if let Some(content_type) = content_type {
        builder = builder.header(http::header::CONTENT_TYPE, content_type);
    }

    Response::from(builder.body(Body::from(body)).unwrap())
}
